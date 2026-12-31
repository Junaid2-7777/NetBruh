//! Optional owner-operated HTTPS echoes. A negative is much harder to earn
//! than a positive. Only complete, attributable pre-TLS timeouts can vote.
use crate::engine::{Check, Outcome, ResultKind as R};
use schannel::{
    schannel_cred::{Direction, Protocol, SchannelCred},
    tls_stream,
};
use socket2::{Domain, Socket, Type};
use std::{
    io::{self, Read, Write},
    net::{IpAddr, SocketAddr, TcpStream},
    os::windows::io::AsRawSocket,
    ptr::{self, null, null_mut},
    sync::{
        atomic::{AtomicUsize, Ordering},
        mpsc, Arc,
    },
    thread,
    time::{Duration, Instant},
};
use windows_sys::Win32::{
    Foundation::GlobalFree,
    NetworkManagement::{Dns::*, IpHelper::*},
    Networking::{WinHttp::*, WinSock::*},
};

const SECOND: Duration = Duration::from_secs(1);
static DNS_IN_FLIGHT: AtomicUsize = AtomicUsize::new(0);

pub struct Plan {
    pub hosts: Arc<[String; 2]>,
    pub index: u32,
    pub kind: Check,
    pub row: crate::model::Row,
    pub cost: crate::model::Cost,
    pub generation: u64,
    pub valid: fn(u64) -> bool,
}

impl Plan {
    fn current(&self) -> bool {
        (self.valid)(self.generation)
            && super::console_owner()
            && super::wlan::allowed_now(self.index, &self.row, self.cost)
    }
    pub fn run(self) -> Outcome {
        let mut echoes = [false; 2];
        let mut results = [R::Unclear; 2];
        let first = match self.kind {
            Check::Scheduled(n) | Check::Extra(n) => (n % 2) as usize,
            _ => 0,
        };
        let end = Instant::now() + 12 * SECOND;
        for i in [first, 1 - first] {
            if !self.current() || Instant::now() >= end {
                break;
            }
            let deadline = end.min(Instant::now() + 6 * SECOND);
            results[i] = self.origin(&self.hosts[i], deadline).unwrap_or_else(|e| e);
            echoes[i] = results[i] == R::Good;
            if results[i] == R::Captive || (echoes[i] && self.kind != Check::Enroll) {
                break;
            }
        }
        let result = if !self.current() || Instant::now() > end {
            echoes = [false; 2];
            R::Unclear
        } else if results.contains(&R::Captive) {
            echoes = [false; 2];
            R::Captive
        } else if echoes == [true, true] || (echoes[first] && self.kind != Check::Enroll) {
            R::Good
        } else if echoes.contains(&true) {
            R::Partial
        } else if results == [R::Miss; 2] {
            R::Miss
        } else {
            results
                .into_iter()
                .find(|r| *r != R::Miss)
                .unwrap_or(R::Unclear)
        };
        Outcome { result, echoes }
    }

    fn origin(&self, host: &str, end: Instant) -> Result<R, R> {
        if !direct_proxy_policy() {
            return Err(R::Policy);
        }
        let families = paths(self.index)?;
        let dns_end = end.min(Instant::now() + 2 * SECOND);
        let (tx, rx) = mpsc::sync_channel(2);
        let mut count = 0;
        for (i, &enabled) in families.iter().enumerate() {
            if !enabled {
                continue;
            }
            if DNS_IN_FLIGHT.fetch_add(1, Ordering::AcqRel) >= 4 {
                DNS_IN_FLIGHT.fetch_sub(1, Ordering::AcqRel);
                return Err(R::Dns);
            }
            let tx = tx.clone();
            let host = super::wide(host);
            let index = self.index;
            let (valid, token) = (self.valid, self.generation);
            if thread::Builder::new()
                .spawn(move || {
                    let value = if valid(token) && Instant::now() < dns_end {
                        resolve(&host, index, i == 1)
                    } else {
                        None
                    };
                    DNS_IN_FLIGHT.fetch_sub(1, Ordering::AcqRel);
                    let _ = tx.send(value);
                })
                .is_err()
            {
                DNS_IN_FLIGHT.fetch_sub(1, Ordering::AcqRel);
                return Err(R::Dns);
            }
            count += 1;
        }
        drop(tx);
        let mut destinations = [None; 2];
        for slot in &mut destinations[..count] {
            *slot = rx
                .recv_timeout(dns_end.saturating_duration_since(Instant::now()))
                .ok()
                .flatten()
                .map(|addr| SocketAddr::new(addr, 443));
        }
        let complete = destinations[..count].iter().all(Option::is_some);
        let mut peers = destinations.into_iter().flatten();
        let first = peers.next().ok_or(R::Dns)?;
        if !self.current() {
            return Err(R::Unclear);
        }
        let finish = end
            .checked_sub(Duration::from_millis(180))
            .ok_or(R::Unclear)?;
        let connected = if let Some(other) = peers.next() {
            self.race([first, other], finish, end)
        } else {
            // Single-family paths already run off the owner thread. The
            // socket has its own deadline and needs no extra thread or queue.
            if !(self.valid)(self.generation) {
                return Err(R::Unclear);
            }
            connect(first, self.index, finish).map(|socket| (first, socket))
        };
        let answer = match connected {
            Ok((peer, socket)) => {
                if !self.current() || Instant::now() >= end {
                    return Err(R::Unclear);
                }
                verify(&socket, peer, self.index)?;
                let bounded = Bounded {
                    socket,
                    end,
                    valid: self.valid,
                    token: self.generation,
                };
                echo(host, bounded, self)?
            }
            Err(R::Miss) if complete => R::Miss,
            _ => return Err(R::Unclear),
        };
        if self.current()
            && Instant::now() < end
            && paths(self.index)? == families
            && direct_proxy_policy()
        {
            return Ok(answer);
        }
        Err(R::Unclear)
    }

    // Race one socket per family. Only the winner can issue a POST.
    fn race(
        &self,
        peers: [SocketAddr; 2],
        finish: Instant,
        end: Instant,
    ) -> Result<(SocketAddr, TcpStream), R> {
        let (tx, rx) = mpsc::sync_channel(2);
        for peer in peers {
            let (tx, idx, valid, token) = (tx.clone(), self.index, self.valid, self.generation);
            thread::Builder::new()
                .spawn(move || {
                    let result = if valid(token) {
                        connect(peer, idx, finish)
                    } else {
                        Err(R::Unclear)
                    };
                    let _ = tx.send((peer, result));
                })
                .map_err(|_| R::Unclear)?;
        }
        drop(tx);
        let mut complete = true;
        for _ in peers {
            let (peer, result) = rx
                .recv_timeout(end.saturating_duration_since(Instant::now()))
                .map_err(|_| R::Unclear)?;
            match result {
                Ok(socket) => return Ok((peer, socket)),
                Err(R::Miss) => (),
                _ => complete = false,
            }
        }
        Err(if complete { R::Miss } else { R::Unclear })
    }
}

fn direct_proxy_policy() -> bool {
    unsafe {
        let mut user = WINHTTP_CURRENT_USER_IE_PROXY_CONFIG::default();
        let mut machine = WINHTTP_PROXY_INFO::default();
        let plain = WinHttpGetIEProxyConfigForCurrentUser(&mut user) != 0
            && user.fAutoDetect == 0
            && user.lpszProxy.is_null()
            && user.lpszAutoConfigUrl.is_null()
            && WinHttpGetDefaultProxyConfiguration(&mut machine) != 0
            && machine.dwAccessType == WINHTTP_ACCESS_TYPE_NO_PROXY
            && machine.lpszProxy.is_null();
        for p in [
            user.lpszProxy,
            user.lpszProxyBypass,
            user.lpszAutoConfigUrl,
            machine.lpszProxy,
            machine.lpszProxyBypass,
        ] {
            if !p.is_null() {
                GlobalFree(p.cast());
            }
        }
        plain
    }
}

// Restrict qualification to a simple, direct routing class. An alternate
// default, split VPN default, forwarding or weak-host routing is inconclusive.
fn paths(index: u32) -> Result<[bool; 2], R> {
    unsafe {
        let mut table = null_mut();
        if index == 0 || GetIpForwardTable2(AF_UNSPEC, &mut table) != 0 || table.is_null() {
            return Err(R::Route);
        }
        let routes = std::slice::from_raw_parts(
            ptr::addr_of!((*table).Table).cast::<MIB_IPFORWARD_ROW2>(),
            (*table).NumEntries as usize,
        );
        let mut enabled = [false; 2];
        let mut conflict = false;
        for r in routes {
            if r.Loopback || r.ValidLifetime == 0 || r.DestinationPrefix.PrefixLength > 1 {
                continue;
            }
            if r.InterfaceIndex != index || r.DestinationPrefix.PrefixLength != 0 {
                conflict = true;
                break;
            }
            enabled[(r.DestinationPrefix.Prefix.si_family == AF_INET6) as usize] = true;
        }
        FreeMibTable(table.cast());
        if conflict {
            return Err(R::Policy);
        }
        if !enabled.contains(&true) {
            return Err(R::Route);
        }
        for (i, family) in [AF_INET, AF_INET6].into_iter().enumerate() {
            if !enabled[i] {
                continue;
            }
            let mut row = MIB_IPINTERFACE_ROW {
                Family: family,
                InterfaceIndex: index,
                ..Default::default()
            };
            if GetIpInterfaceEntry(&mut row) != 0
                || row.ForwardingEnabled
                || row.WeakHostSend
                || row.WeakHostReceive
                || !row.Connected
            {
                return Err(R::Policy);
            }
        }
        Ok(enabled)
    }
}

fn public(ip: IpAddr) -> bool {
    match ip {
        IpAddr::V4(v) => {
            let [a, b, c, _] = v.octets();
            a != 0
                && a < 224
                && !v.is_private()
                && !v.is_link_local()
                && !v.is_loopback()
                && !v.is_documentation()
                && !matches!(
                    (a, b, c),
                    (100, 64..=127, _) | (192, 0, 0) | (192, 88, 99) | (198, 18..=19, _)
                )
        }
        IpAddr::V6(v) => {
            let [a, b, ..] = v.segments();
            (0x2000..=0x3fff).contains(&a)
                && a != 0x2002
                && !(a == 0x2001 && (b <= 0x1ff || b == 0xdb8))
                && a != 0x3fff
        }
    }
}

fn resolve(host: &[u16], index: u32, v6: bool) -> Option<IpAddr> {
    let kind = if v6 { DNS_TYPE_AAAA } else { DNS_TYPE_A };
    let query = DNS_QUERY_REQUEST {
        Version: 1,
        QueryName: host.as_ptr(),
        QueryType: kind,
        QueryOptions: (DNS_QUERY_NO_MULTICAST | DNS_QUERY_TREAT_AS_FQDN) as u64,
        InterfaceIndex: index,
        ..Default::default()
    };
    let mut reply = DNS_QUERY_RESULT {
        Version: 1,
        ..Default::default()
    };
    let mut found = None;
    unsafe {
        if DnsQueryEx(&query, &mut reply, null_mut()) == 0 && reply.QueryStatus == 0 {
            let mut row = reply.pQueryRecords;
            while !row.is_null() {
                if (*row).wType == kind && ((*row).Flags.DW & 3) == 1 {
                    let addr = if v6 {
                        IpAddr::from((*row).Data.AAAA.Ip6Address.IP6Byte)
                    } else {
                        IpAddr::from((*row).Data.A.IpAddress.to_ne_bytes())
                    };
                    if !public(addr) {
                        found = None;
                        break;
                    }
                    found.get_or_insert(addr);
                }
                row = (*row).pNext;
            }
        }
        if !reply.pQueryRecords.is_null() {
            DnsFree(reply.pQueryRecords.cast(), DnsFreeRecordList);
        }
    }
    found
}

fn source(peer: SocketAddr, index: u32) -> Result<IpAddr, R> {
    unsafe {
        let mut dest = SOCKADDR_INET::default();
        match peer.ip() {
            IpAddr::V4(v) => {
                dest.Ipv4.sin_family = AF_INET;
                dest.Ipv4.sin_addr.S_un.S_addr = u32::from_ne_bytes(v.octets());
            }
            IpAddr::V6(v) => {
                dest.Ipv6.sin6_family = AF_INET6;
                dest.Ipv6.sin6_addr.u.Byte = v.octets();
            }
        }
        let mut best = 0;
        let mut route = MIB_IPFORWARD_ROW2::default();
        let mut local = SOCKADDR_INET::default();
        if GetBestInterfaceEx(ptr::addr_of!(dest).cast(), &mut best) != 0
            || best != index
            || GetBestRoute2(null(), index, null(), &dest, 0, &mut route, &mut local) != 0
            || route.InterfaceIndex != index
            || local.si_family != dest.si_family
        {
            return Err(R::Route);
        }
        let mut addr = MIB_UNICASTIPADDRESS_ROW {
            Address: local,
            InterfaceIndex: index,
            ..Default::default()
        };
        if GetUnicastIpAddressEntry(&mut addr) != 0
            || addr.SkipAsSource
            || addr.DadState != IpDadStatePreferred
        {
            return Err(R::Route);
        }
        Ok(if peer.is_ipv4() {
            IpAddr::from(local.Ipv4.sin_addr.S_un.S_addr.to_ne_bytes())
        } else {
            IpAddr::from(local.Ipv6.sin6_addr.u.Byte)
        })
    }
}

fn connect(peer: SocketAddr, index: u32, end: Instant) -> Result<TcpStream, R> {
    let from = source(peer, index)?;
    let v4 = peer.is_ipv4();
    let s = Socket::new(
        if v4 { Domain::IPV4 } else { Domain::IPV6 },
        Type::STREAM,
        None,
    )
    .map_err(|_| R::Route)?;
    let (level, opt, value) = if v4 {
        (IPPROTO_IP, IP_UNICAST_IF, index.to_be())
    } else {
        (IPPROTO_IPV6, IPV6_UNICAST_IF, index)
    };
    if unsafe {
        setsockopt(
            s.as_raw_socket() as usize,
            level,
            opt,
            value.to_ne_bytes().as_ptr(),
            4,
        )
    } != 0
    {
        return Err(R::Route);
    }
    s.bind(&SocketAddr::new(from, 0).into())
        .map_err(|_| R::Route)?;
    let duration = end.saturating_duration_since(Instant::now());
    if duration < SECOND {
        return Err(R::Unclear);
    }
    match s.connect_timeout(&peer.into(), duration) {
        Ok(_) => Ok(s.into()),
        Err(e)
            if e.kind() == io::ErrorKind::TimedOut
                && source(peer, index)? == from
                && s.local_addr()
                    .ok()
                    .and_then(|s| s.as_socket())
                    .is_some_and(|addr| addr.ip() == from) =>
        {
            Err(R::Miss)
        }
        Err(_) => Err(R::Unclear),
    }
}

fn verify(stream: &TcpStream, peer: SocketAddr, index: u32) -> Result<(), R> {
    if stream.peer_addr().ok() != Some(peer)
        || stream.local_addr().map_err(|_| R::Route)?.ip() != source(peer, index)?
    {
        return Err(R::Route);
    }
    Ok(())
}

struct Bounded {
    socket: TcpStream,
    end: Instant,
    valid: fn(u64) -> bool,
    token: u64,
}
impl Bounded {
    fn left(&self) -> io::Result<Duration> {
        if !(self.valid)(self.token) {
            return Err(io::ErrorKind::ConnectionAborted.into());
        }
        self.end
            .checked_duration_since(Instant::now())
            .ok_or(io::ErrorKind::TimedOut.into())
    }
}
impl Read for Bounded {
    fn read(&mut self, b: &mut [u8]) -> io::Result<usize> {
        self.socket.set_read_timeout(Some(self.left()?))?;
        self.socket.read(b)
    }
}
impl Write for Bounded {
    fn write(&mut self, b: &[u8]) -> io::Result<usize> {
        self.socket.set_write_timeout(Some(self.left()?))?;
        self.socket.write(b)
    }
    fn flush(&mut self) -> io::Result<()> {
        self.socket.flush()
    }
}

fn echo(host: &str, stream: Bounded, plan: &Plan) -> Result<R, R> {
    let cred = SchannelCred::builder()
        .enabled_protocols(&[Protocol::Tls12, Protocol::Tls13])
        .acquire(Direction::Outbound)
        .map_err(|_| R::Unclear)?;
    let mut tls = tls_stream::Builder::new()
        .domain(host)
        .connect(cred, stream)
        .map_err(|_| R::Unclear)?;
    if !plan.current() {
        return Err(R::Policy);
    }
    let nonce = crate::model::hex(
        &super::random::<16>().ok_or(R::Unclear)?,
        b"0123456789abcdef",
    );
    let req=format!("POST /netbruh/v1/echo HTTP/1.1\r\nHost: {host}\r\nCache-Control: no-store\r\nContent-Type: text/plain\r\nAccept-Encoding: identity\r\nContent-Length: 32\r\nConnection: close\r\n\r\n{nonce}");
    tls.write_all(req.as_bytes()).map_err(|_| R::Unclear)?;
    tls.flush().map_err(|_| R::Unclear)?;
    let mut data = [0u8; 8192 + 64];
    let mut used = 0;
    loop {
        let got = tls.read(&mut data[used..]).map_err(|_| R::Unclear)?;
        if got == 0 {
            return Err(R::Unclear);
        }
        used += got;
        let mut headers = [httparse::EMPTY_HEADER; 64];
        let mut response = httparse::Response::new(&mut headers);
        if let httparse::Status::Complete(len) =
            response.parse(&data[..used]).map_err(|_| R::Unclear)?
        {
            if len > 8192 {
                return Err(R::Unclear);
            }
            match response.code {
                Some(200) => (),
                Some(300..=399 | 511) => return Err(R::Captive),
                _ => return Err(R::Unclear),
            }
            let mut length = false;
            let mut fresh = false;
            for h in response.headers.iter() {
                if h.name.eq_ignore_ascii_case("content-length") {
                    if length || h.value != b"32" {
                        return Err(R::Unclear);
                    }
                    length = true;
                } else if h.name.eq_ignore_ascii_case("cache-control") {
                    fresh = h.value.eq_ignore_ascii_case(b"no-store");
                } else if [
                    "transfer-encoding",
                    "content-encoding",
                    "set-cookie",
                    "location",
                    "www-authenticate",
                    "proxy-authenticate",
                ]
                .iter()
                .any(|name| h.name.eq_ignore_ascii_case(name))
                {
                    return Err(R::Unclear);
                }
            }
            if !length || !fresh || used > len + 32 {
                return Err(R::Unclear);
            }
            // The header has already passed validation. Finish a fragmented
            // body without reparsing the header after each read.
            while used < len + 32 {
                let got = tls.read(&mut data[used..]).map_err(|_| R::Unclear)?;
                if got == 0 {
                    return Err(R::Unclear);
                }
                used += got;
            }
            return if data[len..used] == *nonce.as_bytes() {
                Ok(R::Good)
            } else {
                Err(R::Unclear)
            };
        } else if used >= 8192 {
            return Err(R::Unclear);
        }
    }
}
