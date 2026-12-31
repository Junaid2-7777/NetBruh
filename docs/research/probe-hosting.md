# Who runs the two reachability checks?

[Calculation records](probe-hosting.json) · [Path attribution and response contract](connectivity.md) · Research and prices reviewed 31 December 2026 UTC

A laptop can stay associated to a Wi-Fi access point long after the upstream connection fails. A **Cloudflare Worker and an AWS Lambda function URL** could provide independent test destinations for that case. An organization could provide two endpoints it controls instead. Before enabling checks, the project would need each endpoint operator’s authorization for this use and volume. No service has been selected, contacted for testing, purchased or deployed.

## Traffic if the machine stays awake

Each armed device gets 720 slots in 24 hours. Alternate which origin goes first. Over 24 hours each receives 360 primary requests. If every first attempt fails, the other origin gets tried too. If both fail, those two attempts have already spent the round’s allowance. A fresh verification after changing networks is a separate, success-only allowance.

| Devices | Healthy per day, both origins total | Both attempted per day, total | Healthy per origin in 30 days | Both attempted per origin in 30 days |
| ---: | ---: | ---: | ---: | ---: |
| 1 | 720 | 1,440 | 10,800 | 21,600 |
| 100 | 72,000 | 144,000 | 1,080,000 | 2,160,000 |
| 10,000 | 7,200,000 | 14,400,000 | 108,000,000 | 216,000,000 |

The optional Healthchecks heartbeat has its own budget and purpose. It is excluded throughout. A check-in can travel through Ethernet while Wi-Fi is broken. Neither its success nor its absence votes on Wi-Fi failover.

## How to keep the two endpoints independent

The project or testing organization would own both deployments. Seek different hosting networks, authoritative DNS, TLS termination, credentials and release schedules. This combination separates hosting, authoritative DNS and TLS termination. Both may still depend on the same client, ISP, recursive DNS resolver, VPN, trust store or application bug.

| Candidate | Why it could work | How it can fail |
| --- | --- | --- |
| A · Cloudflare Worker | Use a dedicated [custom domain in an owned zone](https://developers.cloudflare.com/workers/configuration/routing/custom-domains/). Cloudflare supplies DNS and certificate management. [Default placement](https://developers.cloudflare.com/workers/configuration/placement/) generally runs code near ingress. | A failed zone, challenge page, exhausted quota or shared Cloudflare edge incident can affect the whole hostname. [Cloudflare recommends a production domain](https://developers.cloudflare.com/workers/configuration/routing/workers-dev/) over a hobby subdomain. |
| B · AWS Lambda Event Function URL | Keep the [AWS regional HTTPS hostname](https://docs.aws.amazon.com/lambda/latest/dg/urls-configuration.html) on its own DNS and TLS path. It supports IPv4 and IPv6. The [direct URL](https://docs.aws.amazon.com/lambda/latest/dg/furls-http-invoke-decision.html) has no endpoint surcharge. No gateway, shared CDN or database is needed. | It depends on one AWS region. Check local availability and latency. Some networks may filter public function hostnames. Deleting and recreating a URL changes it. Re-enroll and retest after any change. |

For the first Windows pilot, test both from the intended geography and service account. A US pricing example does not recommend a US endpoint for an Indian user. Confirm where the data can flow. Cloudflare’s [regional processing and metadata controls](https://developers.cloudflare.com/data-localization/how-to/workers/) are part of an [Enterprise add-on](https://developers.cloudflare.com/data-localization/). Its default edge model makes no India-only promise. If regional control is essential, evaluate the owner-hosted option below.

**Authorization comes from the parties operating the endpoints and the user enabling these checks.** The operator needs a named owner, an allowed purpose, capacity, a revocation path and current provider terms covering the intended volume. In particular, [Cloudflare’s self-serve terms, section 2.2.1](https://www.cloudflare.com/terms/) address automated activity and quotas. Check applicability to scheduled traffic to the project’s own Worker and clarify with the provider if uncertain. Review [AWS terms](https://aws.amazon.com/agreement/) and [acceptable use](https://aws.amazon.com/aup/) as well. Price pages confer no permission to borrow vendor test URLs. No external provider approval was obtained during this study.

## What the pair might cost

USD for **30 uninterrupted days** at list rates checked 31 December 2026 UTC. These are conditional estimates with fresh account allowances, no promotional credits, and no other usage. Each logical attempt is modeled as one delivered invocation. The estimates omit taxes, currency conversion, domains, DNS extras, logs, metrics, support, abuse and retries. They are neither invoices nor spending caps.

| Devices and scenario | Requests per day at each origin | Worker Free within daily limit? | Worker Standard | Lambda requests and compute | Standard plus Lambda before transfer |
| --- | ---: | --- | ---: | ---: | ---: |
| 1 healthy | 360 | Yes | $5.00 | $0 | $5.00 |
| 1 both attempted | 720 | Yes | $5.00 | $0 | $5.00 |
| 100 healthy | 36,000 | Yes | $5.00 | $0.016 | $5.016 |
| 100 both attempted | 72,000 | Yes | $5.00 | $0.232 | $5.232 |
| 10,000 healthy | 3,600,000 | No | $35.96 | $21.40 | $57.36 |
| 10,000 both attempted | 7,200,000 | No | $70.52 | $43.00 | $113.52 |

If Workers Free is suitable, subtract the $5 base fee from each of the first four totals. A single test device could fit within both free allowances. At 100 devices even healthy traffic exceeds the assumed monthly AWS request allowance by 80,000. A subscription-free deployment could still incur charges.

### How to recalculate

Let `Q` be monthly invocations **at one provider** and `excess(x)` the larger of zero and `x`.

- [Workers Free](https://developers.cloudflare.com/workers/platform/limits/) gives the **account** 100,000 requests per UTC day, reset at midnight. [Workers pricing](https://developers.cloudflare.com/workers/platform/pricing/), updated 21 December 2026, also limits Free to 10 ms of CPU per invocation. Standard has a $5 monthly base and no extra egress charge. With a hypothetical 1 ms CPU per invocation, Standard costs `5 + 0.30 × excess(Q − 10,000,000) / 1,000,000 + 0.02 × excess(Q × 1 − 30,000,000) / 1,000,000`.
- [AWS’s N. Virginia x86 example](https://aws.amazon.com/lambda/pricing/) gives $0.20 per million requests and $0.0000166667 per GB-second. Assume on-demand execution, 128 MB and **10 ms average billed duration**, including [initialization](https://aws.amazon.com/blogs/compute/aws-lambda-standardizes-billing-for-init-phase/). Lambda then costs `0.20 × excess(Q − 1,000,000) / 1,000,000 + 0.0000166667 × excess(Q × 0.125 × 0.010 − 400,000)` before transfer. CPU time and billed duration are different quantities. Both timings are assumptions. [Free account plans expire](https://docs.aws.amazon.com/awsaccountbilling/latest/aboutv2/free-tier.html). Verify current allowances, account sharing and continued availability. The JSON also gives AWS costs without free requests or compute.
- **Transfer sensitivity.** Lambda references [EC2 data transfer](https://aws.amazon.com/ec2/pricing/on-demand/). AWS lists 100 GB of outbound internet traffic shared across eligible services and regions, excluding China and GovCloud. For illustration use [AWS’s Ohio example](https://aws.amazon.com/vpn/pricing/) of $0.09 per GB above that amount and 2³⁰ bytes per billing GB. Confirm the regional rate and units before deployment. At 10,000 devices, 1 KiB of billed outbound traffic per response gives about **103 GiB healthy or 206 GiB with both attempted**, adding $0.27 or $9.54. At 4 KiB the additions become $28.08 or $65.16. These examples cover outbound AWS traffic only. The [client traffic illustration](connectivity.md) covers both directions.
- **Post-change stress case.** Spending all three control allowances every slot, split evenly, gives 108,000 requests per day per origin at 100 devices. That would exceed Workers Free. At 10,000 devices each host sees 324 million monthly invocations, or about $169.76 combined before transfer. If every extra check goes to one origin, it can receive two requests per slot, above the balanced average of 1.5. A fresh verification can end an incident but never add a failure vote.

A primary timeout can be free if the request never leaves the client, or billable if the response gets lost. Address-family attempts, automatic retries and restarts can increase delivered volume. A synchronized boot can also overload a service whose average load looks tiny. The [machine-readable model](probe-hosting.json) exposes the assumptions.

## Bound the endpoint’s work

Give each endpoint a single versioned path. One possible contract is HTTPS POST, a fresh 16-byte challenge encoded as 32 lowercase hexadecimal characters in the body, and HTTP 200 with precisely those same 32 characters. Reject other shapes. Never reflect arbitrary input, accept a destination URL, fetch another resource, write state or require a key embedded in the desktop app. Apply no-store on both sides. Disable compression, redirects, cookies, credentials and automatic retries. Validate TLS and the expected peer. Keep the [existing ceilings](connectivity.json) of 8 KiB response headers, 64 bytes of body, 6 seconds per origin and 12 seconds total.

Spread initial phases across 120 seconds. Alternate primaries and randomize the initial choice to reduce synchronization after a power cut. With 10,000 awake devices each origin averages about **42 requests/s healthy or 83/s with both attempted**. A simultaneous restart can produce much larger bursts.

- A [public Lambda URL](https://docs.aws.amazon.com/lambda/latest/dg/urls-auth.html) can receive unsolicited traffic. Its address is public information. [Reserved concurrency](https://docs.aws.amazon.com/lambda/latest/dg/urls-configuration.html) constrains requests per second to ten times the reservation and can stop requests at zero. A reservation of nine would barely cover 83/s by that rule alone. Size for measured bursts, duration, throttling and other account limits. [Budget alerts can lag](https://docs.aws.amazon.com/cost-management/latest/userguide/budgets-managing-costs.html).
- [Workers rate limits](https://developers.cloudflare.com/workers/runtime-apis/bindings/rate-limit/) are approximate and local to a Cloudflare location. Count fleet volume independently. A university can put many people behind one address. Tight per-IP limits can turn that shared address into a common point of failure. Reject oversized input early, watch aggregate load and retain a provider-side stop for each service.
- A rate limit, provider error, challenge page, stale echo, TLS failure or access-policy block means **uncertain**. Preserve a working path. A correct reply from either origin breaks the failure run. Only attributed failures satisfying all [path and policy guards](connectivity.md) can support a queue trial. In the current proposal, both calibrated direct destinations must time out across usable families in **two consecutive eligible slots** before a fallback trial. Four timed-out calls produce two path misses and zero hardware votes.

## Privacy and operation

The request needs no stable ID, profile name, address in its payload, token, user account or precise client clock. The receiving network can still see a source IP and timing. A two-minute pattern can reveal when a device is awake. Disclose each operator, geographic scope, purpose, cadence and retention before opt-in. Give the owner a stop control. Keep only aggregate counts, latency and response categories where possible.

| Surface | What to review before enabling it |
| --- | --- |
| Cloudflare | [IP and routing metadata](https://www.cloudflare.com/privacypolicy/) can be processed even with application logging off. [Workers Logs](https://developers.cloudflare.com/workers/observability/logs/workers-logs/) are enabled by default on new Workers. Explicitly disable request logs, traces, payload capture and log exports. Check error paths and [shared observability billing](https://developers.cloudflare.com/observability/pricing/). |
| AWS | A [function URL event](https://docs.aws.amazon.com/lambda/latest/dg/urls-invocation.html) includes source IP, headers and user agent. Never log the event or challenge. [URL metrics](https://docs.aws.amazon.com/lambda/latest/dg/urls-monitoring.html) give counts, errors and latency. CloudTrail invocation data events are optional. [Filter system and application logs](https://docs.aws.amazon.com/lambda/latest/dg/monitoring-cloudwatchlogs-log-level.html), inspect any organization-wide exports and set explicit short retention. [CloudWatch Logs](https://docs.aws.amazon.com/AmazonCloudWatch/latest/logs/Working-with-log-groups-and-streams.html) otherwise keeps records indefinitely. |

Turning off application logs cannot guarantee that providers keep no operational records. Confirm their terms and actual deployed configuration before publishing a retention statement. Treat any temporary debugging as a separate, time-bounded exercise with synthetic clients.

## If the owner already operates a server

An existing organization web host outside the protected LAN can run the same narrow responder with operator authorization. Pair it with a host using a different provider and DNS path. Two names pointing to the same proxy or the same datacenter leave a common outage. The [Caddy HTTPS manager](https://caddyserver.com/docs/automatic-https) can handle certificate renewal. Review [access logs](https://caddyserver.com/docs/caddyfile/directives/log), host logs and upstream load balancers. The owner still handles patching, routing, TLS, monitoring, outages and capacity.

As a cost comparison for **one** host, [DigitalOcean’s bundled Basic listing](https://www.digitalocean.com/pricing/droplets) shows $6/month for 1 GiB memory, one shared vCPU and 1,000 GiB transfer. [Bangalore BLR1](https://docs.digitalocean.com/platform/regional-availability/) lists Basic availability. Check the exact plan, [IPv6 enablement](https://docs.digitalocean.com/products/networking/ipv6/getting-started/quickstart/) and [acceptable use](https://www.digitalocean.com/legal/acceptable-use-policy). [Transfer rules](https://docs.digitalocean.com/products/droplets/details/pricing/) pool usage and price extra outbound traffic at $0.01 per GiB. Newer v5 pricing differs. At 216 million replies and an assumed 4 KiB outgoing each, about 824 GiB would fit within an otherwise unused full allowance. This says nothing about concurrent TLS capacity or operator labor. Compare that option with Lambda as an independent second host.

Before arming, verify both destinations under the actual worker account, simulate quota exhaustion and one provider outage, and prove a stale or mismatched response cannot trigger failover. Track certificate renewal, ownership changes and retirement. Revoke a retired origin in the client before relinquishing its name. If two approved destinations are unavailable, label active internet validation unavailable and keep local link recovery separate.
