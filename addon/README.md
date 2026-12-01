# Home Assistant Add-on: EG4 Bridge

Local monitoring and control for EG4 inverters (including full EG4 6000XP support) bridged directly into Home Assistant via MQTT auto-discovery.

![Supports aarch64 Architecture][aarch64-shield] ![Supports amd64 Architecture][amd64-shield] ![Supports armv7 Architecture][armv7-shield]

## Installation

1. In Home Assistant, go to **Settings → Add-ons → Add-on Store**.
2. Click the **⋮** menu in the top right and select **Repositories**.
3. Add `https://github.com/jschwartz79/eg4-bridge` and click **Add**.
4. Find **EG4 Bridge** in the Add-on Store and click **Install**.
5. Configure your inverter's local dongle IP, inverter serial, datalogger serial, and MQTT credentials under the **Configuration** tab, then start the add-on.

## Notes

- `homeassistant_enabled: true` and `publish_holdings_on_connect: true` are enabled by default so all EG4 6000XP sensors, switches, selects, numbers, and time windows appear automatically in Home Assistant under the MQTT integration.
- Set `read_only: true` (globally or per inverter) if you only want read-only monitoring.
- Leave `mqtt.host` blank to auto-detect the Home Assistant Mosquitto add-on service.

[aarch64-shield]: https://img.shields.io/badge/aarch64-yes-green.svg
[amd64-shield]: https://img.shields.io/badge/amd64-yes-green.svg
[armv7-shield]: https://img.shields.io/badge/armv7-yes-green.svg
