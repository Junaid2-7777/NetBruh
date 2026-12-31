# How long should a watchdog wait?

**Sensitivity analysis · 31 December 2026 UTC** · [All inputs, formulas and calculations](timing.json) · [Reachability research](connectivity.md)

Suppose the laptop is still associated and Windows emits no change event. An event-only utility can miss an entire outage. Polling every five seconds catches it quickly, but wakes the process 24 times as often as a two-minute check. The right question is how long the owner's job can wait and how much risk the owner accepts when a test is wrong.

## Delay versus traffic

These are calculated examples. For a sustained loss at a uniformly random phase in a schedule of period **T**, the mean delay to the next slot is T/2. The start of the kth qualifying check falls between (k−1)T and kT after loss. Add request deadlines, scheduling delays and the repair itself. An outage shorter than T can escape the schedule entirely. No sleep, event hints or missed slots are assumed.

| Period | Slots/day | Mean first | Second | Third | Sixth | 30-day MiB¹ |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| 5 s | 17,280 | 2.5 s | 5–10 s | 10–15 s | 25–30 s | 4050.00 |
| 15 s | 5,760 | 7.5 s | 15–30 s | 30–45 s | 75–90 s | 1350.00 |
| 30 s | 2,880 | 15 s | 30–60 s | 60–90 s | 150–180 s | 675.00 |
| 60 s | 1,440 | 30 s | 60–120 s | 120–180 s | 300–360 s | 337.50 |
| 120 s | 720 | 60 s | 120–240 s | 240–360 s | 600–720 s | 168.75 |
| 300 s | 288 | 150 s | 300–600 s | 600–900 s | 1500–1800 s | 67.50 |

¹ One illustrative 8 KiB exchange per slot, awake around the clock. Includes neither a second control nor the separate heartbeat. The 120-second cadence comes from the [dorm example](watchdog.md). A real byte count requires wire measurements. See [hosting alternatives](probe-hosting.md).

A fast path for a reported loss of association and a slower path for an upstream outage can coexist. A Wi-Fi disconnect event can begin a short settling period at once. A weak internet signal from Windows can bring forward an observation. Neither should manufacture three misses in a few seconds. For the first release, measure how many silent upstream incidents actually need the second scheduled check and how long users wait.

## How independent are two failures?

[Richter et al.](https://thunderping.cs.umd.edu/papers/imc18-outages.pdf#page=1) distinguished visible disruptions from actual service outages, including effects of address changes. [Grover et al.](https://conferences.sigcomm.org/imc/2013/papers/imc061-groverA.pdf#page=4) showed that residential heartbeat gaps can also mean power-off. Both studied broader network measurements. Neither supplies an error rate for this app. [RFC 10084](https://www.rfc-editor.org/rfc/rfc10084.html) describes assessing quality against application-specific requirements. A backup being usable for a heartbeat may still be inadequate for a remote desktop session.

Consider **21,600** awake slots in 30 days. Let `q` be the chance of a whole round producing a misleading miss on a usable network. Let `c` be the chance of another miss after a miss. In a stationary two-state Markov model the expected number of overlapping windows of k consecutive misses is `(21600 − k + 1) × q × c^(k − 1)`. These inputs are illustrative assumptions, **not measured rates**.

| Hypothesis | q | c | Expected pairs | Expected triples | Expected sixes |
| --- | ---: | ---: | ---: | ---: | ---: |
| One destination fails independently 1% of the time | .01 | .01 | 2.16 | .0216 | 2.16 × 10⁻⁸ |
| Two destinations each fail 1% independently in every respect | .0001 | .0001 | .000216 | 2.16 × 10⁻⁸ | 2.16 × 10⁻²⁰ |
| One cause hits both 1% of the time, independent across rounds | .01 | .01 | 2.16 | .0216 | 2.16 × 10⁻⁸ |
| Same 1% marginal chance, but a miss persists half the time | .01 | .5 | 108.00 | 54.00 | 6.75 |

Overlapping windows count observations, not distinct incidents or actions. A common resolver, campus firewall, clock problem or bad software update can correlate checks. Multiple providers help with one host failing. They offer little protection when both requests travel through the same obstruction. Test common-cause faults directly. Block hardware actions on ambiguous evidence and keep a durable cap on repeated actions.

## What a two-minute outside check can prove

With a 120-second expected period and an example 180-second grace, a receiver can declare a check late at minute 2 and down at minute 5 after the last accepted arrival. The owner may hear later. If power disappears just before the next arrival, about three minutes of silence after power loss could suffice. [The provider's current Hobbyist page](https://healthchecks.io/pricing/) lists 20 monitored jobs and 100 log entries per job. With only successful two-minute pings that is **198 minutes from the oldest to newest timestamp**. The exact alert time and history depend on account settings. Preserve a small local incident record for the owner returning the next morning.

## What a clean test run can prove

For n independent identical binary trials with zero adverse events, the one-sided 95% upper bound solves `(1 − p)^n = 0.05`, or `p = 1 − 0.05^(1/n)`. See the [NIST exact binomial method](https://www.itl.nist.gov/div898/software/dataplot/refman1/auxillar/propconf.htm). With zero failures in 30 trials that bound is still about **9.5%**. At 300 it is **0.99%**, and at 3,000 about **0.10%**. Repeating one driver on one PC rarely satisfies independence. Treat small device trials as qualification of a particular path. Report actual trial counts, adverse outcomes, missed observations and device concentration. Avoid using a clean demonstration to promise an uptime percentage.
