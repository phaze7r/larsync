---
name: nayatelbooster
description: Use when Wi-Fi is slow, laggy or dropping on a Nayatel Huawei EchoLife EG8145V5 router, when phones keep reconnecting or won't stay on 5 GHz, or when changing its channels, width, SSID or Band Steering.
---

# Nayatel Booster (Huawei EG8145V5)

Find the cause first. Change one setting at a time, test it, and put it back if it is not better.
Seen on firmware V5R022C10S186, account `Epuser`; other firmware may differ.

## Limits

- The user logs in and types every password. Never read, type, log or repeat one, or untick **Hide**.
- State each change and get a yes before Apply. Never touch WAN, ONT, reboot or reset.
- Do not bypass the login or guess passwords or ISP accounts.

## Check in this order

1. **Bands match.** If one SSID name covers both bands, ask the user to compare the passwords. A
   mismatch looks like channel trouble: phones reconnect, 5 GHz lasts seconds with receive rate 0,
   while 2.4 GHz devices stay up.
2. **Reconnecting devices.** Short Online Duration on phones only: go back to step 1. On every device:
   the router's Wi-Fi went down; note the time and check the PC's Wi-Fi log.
3. **Line and router.** Optical RX inside the range shown, CPU and memory normal, plan speed known.
   Wi-Fi cannot beat the plan.
4. **This PC.** Ping the router idle and under load, check its own uploads, and whether it has 5 GHz.
5. **Channels.** Only now.

## Where things are

| Need | Page |
|---|---|
| Health | System Information > Device, Optical |
| Devices (SSID1 = 2.4 GHz, SSID5 = 5 GHz) | System Information > User Device Information |
| 5 GHz clients and neighbours | System Information > WLAN > 5 GHz > Neighbor AP and STA |
| Name, password, security | Advanced > WLAN > 2.4G / 5G Basic |
| Channel, width | Advanced > WLAN > 2.4G / 5G Advanced |
| Band Steering | Advanced > WLAN > 5G Advanced |

Content is in an iframe and menus animate: take a screenshot before each click, and reload the page
to confirm a saved change. The neighbour query may disconnect all devices.

## Band Steering

Only turn it on when both bands have the same name, password, WPA2 and AES. The user sets the
password under 5G Basic; then devices forget the network and rejoin. Two names: leave it off.

## Channels

- 2.4 GHz: 20 MHz. Run at least 3 tests before and after; results swing a lot. A channel that looks
  emptier can test slower.
- 5 GHz: 149, 153, 157 and 161 form one 80 MHz block, so 80 MHz overlaps all of them. 157/161 at
  40 MHz can avoid networks on 149/153. 165 is 20 MHz only and some devices may not find it.
- Neighbour lists show the main channel, not the width. Zero listed is not proof of empty air.
- Stay inside the Regulatory Domain already set.

## Done when

The phone stays connected, reconnects within seconds after 5 to 10 minutes locked, and Online
Duration keeps growing. Report old and new values, what was not tested, and how to undo.
