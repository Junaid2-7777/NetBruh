//! Read Windows' saved profiles and request one exact profile. Never retrieve
//! profile XML, and never disconnect, change a radio or rewrite OS preferences.
#![allow(non_upper_case_globals)]
use crate::model::*;
use std::{
    ffi::c_void,
    mem::{offset_of, size_of},
    ptr::{self, null, null_mut},
    slice,
    sync::{Arc, OnceLock},
};
use windows_sys::{
    core::GUID,
    Win32::{
        Foundation::*,
        NetworkManagement::{IpHelper::*, Ndis::*, WiFi::*, WindowsConnectionManager::*},
        Networking::WinSock::*,
    },
};

#[derive(Clone)]
pub enum Notice {
    Route,
    Scan(Guid, bool),
    Changed(Guid),
    Profiles(Guid, Option<Box<[u16]>>),
    Intent(Guid),
    Done(Guid, Box<[u16]>, Box<[u8]>, u32),
}

static NOTIFY: OnceLock<fn(Notice)> = OnceLock::new();

fn send(n: Notice) {
    if let Some(f) = NOTIFY.get() {
        f(n);
    }
}

fn bytes(g: GUID) -> Guid {
    // GUID is repr(C) with no padding. Keep Windows' in-memory byte order.
    unsafe { std::mem::transmute::<GUID, Guid>(g) }
}
fn guid(b: Guid) -> GUID {
    unsafe { std::mem::transmute::<Guid, GUID>(b) }
}
fn units(s: &[u16]) -> &[u16] {
    &s[..s.iter().position(|v| *v == 0).unwrap_or(s.len())]
}
fn trim(s: &[u16]) -> Box<[u16]> {
    units(s).into()
}
fn nul_name(name: &[u16]) -> Option<[u16; 256]> {
    if name.is_empty() || name.len() >= 256 || name.contains(&0) {
        return None;
    }
    let mut out = [0; 256];
    out[..name.len()].copy_from_slice(name);
    Some(out)
}

unsafe extern "system" fn notify(p: *mut L2_NOTIFICATION_DATA, _: *mut c_void) {
    let Some(data) = p.as_ref() else {
        return;
    };
    if data.NotificationSource != WLAN_NOTIFICATION_SOURCE_ACM {
        return;
    }
    let id = bytes(data.InterfaceGuid);
    let code = data.NotificationCode as i32;
    let payload = data.pData;
    let len = data.dwDataSize as usize;
    match code {
        wlan_notification_acm_scan_complete => send(Notice::Scan(id, true)),
        wlan_notification_acm_scan_fail => send(Notice::Scan(id, false)),
        // These reports often follow a completed scan. They carry neither
        // a new association nor an independent list timestamp. In particular
        // they must not erase a just-observed post-drop scan.
        wlan_notification_acm_scan_list_refresh
        | wlan_notification_acm_screen_power_change
        | wlan_notification_acm_background_scan_enabled
        | wlan_notification_acm_background_scan_disabled
        | wlan_notification_acm_network_available
        | wlan_notification_acm_network_not_available
        | wlan_notification_acm_profiles_exhausted => (),
        wlan_notification_acm_autoconf_disabled => send(Notice::Intent(id)),
        wlan_notification_acm_profile_name_change => {
            let name = if !payload.is_null()
                && len >= 2
                && len.is_multiple_of(2)
                && (payload as usize).is_multiple_of(2)
            {
                let s = slice::from_raw_parts(payload.cast::<u16>(), (len / 2).min(256));
                s.iter()
                    .position(|v| *v == 0)
                    .filter(|n| *n > 0)
                    .map(|n| s[..n].into())
            } else {
                None
            };
            send(Notice::Profiles(id, name));
        }
        wlan_notification_acm_disconnected
        | wlan_notification_acm_connection_complete
        | wlan_notification_acm_connection_attempt_fail => {
            if !payload.is_null() && len >= offset_of!(WLAN_CONNECTION_NOTIFICATION_DATA, dwFlags) {
                // Read only the prefix. The variable XML tail is never copied.
                let c = payload.cast::<WLAN_CONNECTION_NOTIFICATION_DATA>();
                let reason = ptr::addr_of!((*c).wlanReasonCode).read_unaligned();
                if matches!(
                    reason,
                    WLAN_REASON_CODE_USER_CANCELLED
                        | WLAN_REASON_CODE_USER_DENIED
                        | WLAN_REASON_CODE_MSMSEC_CANCELLED
                ) {
                    send(Notice::Intent(id));
                }
                if code == wlan_notification_acm_connection_complete {
                    let profile = ptr::addr_of!((*c).strProfileName).read_unaligned();
                    let ssid = ptr::addr_of!((*c).dot11Ssid).read_unaligned();
                    if let Some(s) = ssid.ucSSID.get(..ssid.uSSIDLength as usize) {
                        send(Notice::Done(id, trim(&profile), s.into(), reason));
                        return;
                    }
                }
            }
            send(Notice::Changed(id));
        }
        _ => send(Notice::Changed(id)),
    }
}

unsafe extern "system" fn route(_: *const c_void, _: *const MIB_IPFORWARD_ROW2, _: i32) {
    send(Notice::Route);
}
unsafe extern "system" fn address(_: *const c_void, _: *const MIB_UNICASTIPADDRESS_ROW, _: i32) {
    send(Notice::Route);
}
unsafe extern "system" fn interface(_: *const c_void, _: *const MIB_IPINTERFACE_ROW, _: i32) {
    send(Notice::Route);
}
unsafe extern "system" fn hint(_: *const c_void, _: NL_NETWORK_CONNECTIVITY_HINT) {
    send(Notice::Route);
}

struct Buffer<T>(*mut T);
impl<T> Drop for Buffer<T> {
    fn drop(&mut self) {
        if !self.0.is_null() {
            unsafe {
                WlanFreeMemory(self.0.cast());
            }
        }
    }
}

pub struct Client {
    handle: HANDLE,
    subscriptions: [HANDLE; 4],
}
impl Drop for Client {
    fn drop(&mut self) {
        unsafe {
            WlanRegisterNotification(self.handle, 0, 0, None, null(), null(), null_mut());
            for h in self.subscriptions {
                if !h.is_null() {
                    CancelMibChangeNotify2(h);
                }
            }
            WlanCloseHandle(self.handle, null());
        }
    }
}

fn ok(code: u32) -> Result<(), u32> {
    if code == 0 {
        Ok(())
    } else {
        Err(code)
    }
}

impl Client {
    pub fn open(callback: fn(Notice)) -> Result<Client, u32> {
        let _ = NOTIFY.set(callback);
        unsafe {
            let mut h = null_mut();
            let mut version = 0;
            ok(WlanOpenHandle(2, null(), &mut version, &mut h))?;
            let mut client = Client {
                handle: h,
                subscriptions: [null_mut(); 4],
            };
            ok(WlanRegisterNotification(
                h,
                WLAN_NOTIFICATION_SOURCE_ACM,
                0,
                Some(notify),
                null(),
                null(),
                null_mut(),
            ))?;
            let s = &mut client.subscriptions;
            ok(NotifyRouteChange2(
                AF_UNSPEC,
                Some(route),
                null(),
                false,
                &mut s[0],
            ))?;
            ok(NotifyUnicastIpAddressChange(
                AF_UNSPEC,
                Some(address),
                null(),
                false,
                &mut s[1],
            ))?;
            ok(NotifyIpInterfaceChange(
                AF_UNSPEC,
                Some(interface),
                null(),
                false,
                &mut s[2],
            ))?;
            ok(NotifyNetworkConnectivityHintChange(
                Some(hint),
                null(),
                false,
                &mut s[3],
            ))?;
            Ok(client)
        }
    }
    fn devices(&self, facts: &mut Facts, previous: &Facts) -> Result<Option<(u32, i32)>, u32> {
        let mut buf = Buffer::<WLAN_INTERFACE_INFO_LIST>(null_mut());
        unsafe {
            ok(WlanEnumInterfaces(self.handle, null(), &mut buf.0))?;
            let n = (*buf.0).dwNumberOfItems;
            if n > 128 {
                return Err(ERROR_INVALID_DATA);
            }
            let list = slice::from_raw_parts(
                ptr::addr_of!((*buf.0).InterfaceInfo).cast::<WLAN_INTERFACE_INFO>(),
                n as usize,
            );
            // Recheck every interface and index. Only the display list
            // can be reused, and only when order, IDs and names all match.
            let mut physical = [0u8; 128];
            let mut count = 0;
            let mut selected = None;
            for (pos, i) in list.iter().enumerate() {
                let mut row = MIB_IF_ROW2::default();
                if ConvertInterfaceGuidToLuid(&i.InterfaceGuid, &mut row.InterfaceLuid) != 0
                    || GetIfEntry2(&mut row) != 0
                    || row.Type != IF_TYPE_IEEE80211
                    || row.InterfaceAndOperStatusFlags._bitfield & 1 == 0
                    || bytes(row.InterfaceGuid) != bytes(i.InterfaceGuid)
                    || !matches!(
                        row.PhysicalMediumType,
                        NdisPhysicalMediumNative802_11 | NdisPhysicalMediumWirelessLan
                    )
                {
                    continue;
                }
                physical[count] = pos as u8;
                count += 1;
                if selected.is_none() && facts.adapter == Some(bytes(i.InterfaceGuid)) {
                    selected = Some((row.InterfaceIndex, i.isState));
                }
            }
            let devices = physical[..count].iter().map(|&pos| &list[pos as usize]);
            facts.devices = if count == previous.devices.len()
                && devices.clone().zip(&*previous.devices).all(|(raw, old)| {
                    bytes(raw.InterfaceGuid) == old.id
                        && display_chars(units(&raw.strInterfaceDescription)).eq(old.name.chars())
                }) {
                Arc::clone(&previous.devices)
            } else {
                devices
                    .map(|i| Device {
                        id: bytes(i.InterfaceGuid),
                        name: clean_wide(units(&i.strInterfaceDescription)),
                    })
                    .collect()
            };
            Ok(selected)
        }
    }

    fn query(&self, id: &GUID, op: i32) -> Result<(Buffer<c_void>, usize), u32> {
        unsafe {
            let mut buf = Buffer(null_mut());
            let mut size = 0;
            ok(WlanQueryInterface(
                self.handle,
                id,
                op,
                null(),
                &mut size,
                &mut buf.0,
                null_mut(),
            ))?;
            if buf.0.is_null() {
                return Err(ERROR_INVALID_DATA);
            }
            Ok((buf, size as usize))
        }
    }

    fn radio(&self, id: &GUID) -> Result<bool, u32> {
        let (buf, n) = self.query(id, wlan_intf_opcode_radio_state)?;
        if n < 4 {
            return Err(ERROR_INVALID_DATA);
        }
        unsafe {
            let count = buf.0.cast::<u32>().read() as usize;
            if count == 0 || count > 64 || n < 4 + count * size_of::<WLAN_PHY_RADIO_STATE>() {
                return Err(ERROR_INVALID_DATA);
            }
            let states =
                slice::from_raw_parts(buf.0.byte_add(4).cast::<WLAN_PHY_RADIO_STATE>(), count);
            Ok(states.iter().any(|s| {
                s.dot11HardwareRadioState == dot11_radio_state_on
                    && s.dot11SoftwareRadioState == dot11_radio_state_on
            }))
        }
    }

    fn profiles(&self, id: &GUID, previous: &Arc<[Profile]>) -> Result<Arc<[Profile]>, u32> {
        unsafe {
            let mut buf = Buffer::<WLAN_PROFILE_INFO_LIST>(null_mut());
            ok(WlanGetProfileList(self.handle, id, null(), &mut buf.0))?;
            let n = (*buf.0).dwNumberOfItems;
            if n > 4096 {
                return Err(ERROR_INVALID_DATA);
            }
            let list = slice::from_raw_parts(
                ptr::addr_of!((*buf.0).ProfileInfo).cast::<WLAN_PROFILE_INFO>(),
                n as usize,
            );
            let scope =
                |p: &WLAN_PROFILE_INFO| p.dwFlags & (WLAN_PROFILE_USER | WLAN_PROFILE_GROUP_POLICY);
            // Always validate against the new Windows list, including its
            // order and scope. Stable snapshots need no per-name allocations.
            if list.len() == previous.len()
                && list.iter().zip(previous.iter()).all(|(raw, old)| {
                    scope(raw) == old.scope && units(&raw.strProfileName) == old.name.as_ref()
                })
            {
                return Ok(Arc::clone(previous));
            }
            Ok(list
                .iter()
                .map(|p| Profile {
                    name: trim(&p.strProfileName),
                    scope: scope(p),
                    cost: Cost::Unknown,
                })
                .collect())
        }
    }

    fn visible(&self, id: &GUID) -> Result<Vec<Visible>, u32> {
        unsafe {
            let mut buf = Buffer::<WLAN_AVAILABLE_NETWORK_LIST>(null_mut());
            ok(WlanGetAvailableNetworkList(
                self.handle,
                id,
                0,
                null(),
                &mut buf.0,
            ))?;
            let n = (*buf.0).dwNumberOfItems;
            if n > 4096 {
                return Err(ERROR_INVALID_DATA);
            }
            let list = slice::from_raw_parts(
                ptr::addr_of!((*buf.0).Network).cast::<WLAN_AVAILABLE_NETWORK>(),
                n as usize,
            );
            let mut rows = Vec::with_capacity(list.len());
            for v in list {
                if v.dot11BssType != dot11_BSS_type_infrastructure || v.uNumberOfBssids == 0 {
                    continue;
                }
                let Some(ssid) = v.dot11Ssid.ucSSID.get(..v.dot11Ssid.uSSIDLength as usize) else {
                    continue;
                };
                if ssid.is_empty() || ssid.iter().all(|b| *b == 0) {
                    continue;
                }
                rows.push(Visible {
                    choice: Choice {
                        ssid: ssid.into(),
                        auth: v.dot11DefaultAuthAlgorithm,
                        cipher: v.dot11DefaultCipherAlgorithm,
                        secured: v.bSecurityEnabled != 0,
                    },
                    profile: if v.dwFlags & WLAN_AVAILABLE_NETWORK_HAS_PROFILE != 0 {
                        trim(&v.strProfileName)
                    } else {
                        Box::default()
                    },
                    possible: v.bNetworkConnectable != 0,
                    signal: v.wlanSignalQuality.min(100),
                });
            }
            Ok(rows)
        }
    }

    pub fn snapshot(
        &self,
        p: &Policy,
        scanned: Option<u64>,
        previous: &Facts,
    ) -> Result<Facts, u32> {
        let mut f = Facts {
            adapter: p.adapter,
            ..Facts::default()
        };
        let selected = self.devices(&mut f, previous)?;
        let Some(active) = p.adapter else {
            return Ok(f);
        };
        let Some((index, state)) = selected else {
            f.issue = Some("Selected Wi-Fi adapter missing. Reconnect it or choose another.");
            return Ok(f);
        };
        let id = guid(active);
        f.index = index;
        if state == wlan_interface_state_not_ready || !self.radio(&id)? {
            f.link = Link::RadioOff;
            return Ok(f);
        }
        f.profiles = self.profiles(&id, &previous.profiles)?;
        f.link = match state {
            wlan_interface_state_connected => Link::Joined,
            wlan_interface_state_disconnected => Link::Down,
            _ => Link::Changing,
        };
        if f.link == Link::Joined {
            let (data, n) = self.query(&id, wlan_intf_opcode_current_connection)?;
            if n < size_of::<WLAN_CONNECTION_ATTRIBUTES>() {
                return Err(ERROR_INVALID_DATA);
            }
            let c = unsafe { &*data.0.cast::<WLAN_CONNECTION_ATTRIBUTES>() };
            let a = &c.wlanAssociationAttributes;
            let s = &c.wlanSecurityAttributes;
            if c.isState != wlan_interface_state_connected
                || a.dot11BssType != dot11_BSS_type_infrastructure
            {
                f.link = Link::Changing;
                // No cost observation belongs to this transitional link.
                if f.profiles.iter().any(|p| p.cost != Cost::Unknown) {
                    for p in Arc::make_mut(&mut f.profiles) {
                        p.cost = Cost::Unknown;
                    }
                }
                return Ok(f);
            }
            let name = units(&c.strProfileName);
            let scope = f
                .profiles
                .iter()
                .find(|p| {
                    p.name.as_ref() == name
                        && s.bOneXEnabled == 0
                        && matches!(
                            c.wlanConnectionMode,
                            wlan_connection_mode_profile | wlan_connection_mode_auto
                        )
                })
                .map_or(u32::MAX, |p| p.scope);
            let ssid = a
                .dot11Ssid
                .ucSSID
                .get(..a.dot11Ssid.uSSIDLength as usize)
                .ok_or(ERROR_INVALID_DATA)?;
            f.signal = a.wlanSignalQuality.min(100);
            f.addressed = p.hosts.is_none() || addressed(index);
            let (auth, cipher, secured) = (
                s.dot11AuthAlgorithm,
                s.dot11CipherAlgorithm,
                s.bSecurityEnabled != 0,
            );
            // Share an identity only after checking every field returned by
            // Windows. Signal, addressing and effective costs are always new.
            f.current = previous
                .current
                .as_ref()
                .filter(|k| {
                    k.adapter == active
                        && k.scope == scope
                        && k.profile.as_ref() == name
                        && k.choice.ssid.as_ref() == ssid
                        && k.choice.auth == auth
                        && k.choice.cipher == cipher
                        && k.choice.secured == secured
                })
                .cloned()
                .or_else(|| {
                    Some(Arc::new(Binding {
                        adapter: active,
                        profile: name.into(),
                        scope,
                        choice: Choice {
                            ssid: ssid.into(),
                            auth,
                            cipher,
                            secured,
                        },
                    }))
                });
        }
        // Restrict WCM calls to approved profiles and the associated profile.
        for i in 0..f.profiles.len() {
            let profile = &f.profiles[i];
            let current = f
                .current
                .as_ref()
                .is_some_and(|k| k.profile == profile.name);
            let mut value = Cost::Unknown;
            if current || p.rows.iter().any(|r| r.key.profile == profile.name) {
                value = cost(&id, &profile.name);
                if current {
                    (value, f.portal) = live_cost(index, value);
                }
            }
            if value != profile.cost {
                Arc::make_mut(&mut f.profiles)[i].cost = value;
            }
        }
        // A cache read cannot create fresh evidence. Query Windows when
        // there is a valid scan stamp, including on connection preflight.
        if scanned.is_some() {
            f.nearby = self.visible(&id)?.into();
        }
        f.scanned = scanned;
        Ok(f)
    }

    pub fn scan(&self, id: Guid) -> Result<(), u32> {
        unsafe { ok(WlanScan(self.handle, &guid(id), null(), null(), null())) }
    }

    pub fn request(&self, key: &Binding) -> Result<(), u32> {
        if !key.valid() {
            return Err(ERROR_INVALID_DATA);
        }
        let profile = nul_name(&key.profile).ok_or(ERROR_INVALID_DATA)?;
        let mut ssid = DOT11_SSID {
            uSSIDLength: key.choice.ssid.len() as u32,
            ..Default::default()
        };
        ssid.ucSSID[..key.choice.ssid.len()].copy_from_slice(&key.choice.ssid);
        let params = WLAN_CONNECTION_PARAMETERS {
            wlanConnectionMode: wlan_connection_mode_profile,
            strProfile: profile.as_ptr(),
            pDot11Ssid: &mut ssid,
            pDesiredBssidList: null_mut(),
            dot11BssType: dot11_BSS_type_infrastructure,
            dwFlags: 0,
        };
        unsafe {
            ok(WlanConnect(
                self.handle,
                &guid(key.adapter),
                &params,
                null(),
            ))
        }
    }
}

fn addressed(index: u32) -> bool {
    unsafe {
        let mut table = null_mut();
        if GetUnicastIpAddressTable(AF_UNSPEC, &mut table) != 0 || table.is_null() {
            return false;
        }
        let rows = slice::from_raw_parts(
            ptr::addr_of!((*table).Table).cast::<MIB_UNICASTIPADDRESS_ROW>(),
            (*table).NumEntries as usize,
        );
        let usable = rows.iter().any(|r| {
            if r.InterfaceIndex != index
                || r.DadState != IpDadStatePreferred
                || r.SkipAsSource
                || r.ValidLifetime == 0
            {
                return false;
            }
            match r.Address.si_family {
                AF_INET => {
                    let addr =
                        std::net::Ipv4Addr::from(r.Address.Ipv4.sin_addr.S_un.S_addr.to_ne_bytes());
                    !addr.is_loopback() && !addr.is_link_local() && !addr.is_unspecified()
                }
                AF_INET6 => {
                    let addr = std::net::Ipv6Addr::from(r.Address.Ipv6.sin6_addr.u.Byte);
                    !addr.is_loopback() && !addr.is_unicast_link_local() && !addr.is_unspecified()
                }
                _ => false,
            }
        });
        FreeMibTable(table.cast());
        usable
    }
}

fn live_cost(index: u32, cost: Cost) -> (Cost, bool) {
    let mut hint = NL_NETWORK_CONNECTIVITY_HINT::default();
    if unsafe { GetNetworkConnectivityHintForInterface(index, &mut hint) } != 0 {
        return (
            if cost == Cost::Free {
                Cost::Unknown
            } else {
                cost
            },
            false,
        );
    }
    let effective =
        if hint.ApproachingDataLimit || hint.OverDataLimit || hint.Roaming || cost == Cost::Veto {
            Cost::Veto
        } else if matches!(
            hint.ConnectivityCost,
            NetworkConnectivityCostHintFixed | NetworkConnectivityCostHintVariable
        ) || cost == Cost::Metered
        {
            Cost::Metered
        } else if hint.ConnectivityCost == NetworkConnectivityCostHintUnrestricted
            && cost == Cost::Free
        {
            Cost::Free
        } else {
            Cost::Unknown
        };
    (
        effective,
        hint.ConnectivityLevel == NetworkConnectivityLevelHintConstrainedInternetAccess,
    )
}

pub fn allowed_now(index: u32, row: &Row, original: Cost) -> bool {
    let id = guid(row.key.adapter);
    let mut luid = NET_LUID_LH::default();
    let mut current = 0;
    unsafe {
        if ConvertInterfaceGuidToLuid(&id, &mut luid) != 0
            || ConvertInterfaceLuidToIndex(&luid, &mut current) != 0
            || current != index
        {
            return false;
        }
    }
    let (effective, portal) = live_cost(index, cost(&id, &row.key.profile));
    !portal && effective == original && row.allows(effective)
}

fn cost(id: &GUID, profile: &[u16]) -> Cost {
    let Some(name) = nul_name(profile) else {
        return Cost::Unknown;
    };
    unsafe {
        let mut buf = null_mut();
        let mut n = 0;
        if WcmQueryProperty(
            id,
            name.as_ptr(),
            wcm_intf_property_connection_cost,
            null(),
            &mut n,
            &mut buf,
        ) != 0
            || buf.is_null()
        {
            return Cost::Unknown;
        }
        let flags = if n as usize >= size_of::<WCM_CONNECTION_COST_DATA>() {
            (*buf.cast::<WCM_CONNECTION_COST_DATA>()).ConnectionCost
        } else {
            0
        };
        WcmFreeMemory(buf.cast());
        match flags {
            1 => Cost::Free,
            2 | 4 => Cost::Metered,
            x if x & 0xf0000 != 0 => Cost::Veto,
            _ => Cost::Unknown,
        }
    }
}

pub fn denied(code: u32) -> bool {
    matches!(
        code,
        ERROR_ACCESS_DENIED
            | WLAN_REASON_CODE_GP_DENIED
            | WLAN_REASON_CODE_USER_DENIED
            | WLAN_REASON_CODE_MSMSEC_BASE..=WLAN_REASON_CODE_MSMSEC_END
    )
}
