#!/usr/bin/with-contenv bashio
set -euo pipefail

bashio::log.info "Generating eg4-bridge configuration from add-on options..."

MQTT_SVC_HOST=""
MQTT_SVC_PORT=""
MQTT_SVC_USER=""
MQTT_SVC_PASS=""

if bashio::services.available "mqtt"; then
    MQTT_SVC_HOST="$(bashio::services mqtt "host" || true)"
    MQTT_SVC_PORT="$(bashio::services mqtt "port" || true)"
    MQTT_SVC_USER="$(bashio::services mqtt "username" || true)"
    MQTT_SVC_PASS="$(bashio::services mqtt "password" || true)"
fi

MQTT_SVC_HOST="${MQTT_SVC_HOST}" \
MQTT_SVC_PORT="${MQTT_SVC_PORT}" \
MQTT_SVC_USER="${MQTT_SVC_USER}" \
MQTT_SVC_PASS="${MQTT_SVC_PASS}" \
python3 - <<'PY'
import json
import os
import yaml

with open("/data/options.json", "r", encoding="utf-8") as f:
    cfg = json.load(f)

mqtt = cfg.get("mqtt", {})
if not mqtt.get("host") and os.environ.get("MQTT_SVC_HOST"):
    mqtt["host"] = os.environ["MQTT_SVC_HOST"]
    if os.environ.get("MQTT_SVC_PORT"):
        mqtt["port"] = int(os.environ["MQTT_SVC_PORT"])
if not mqtt.get("username"):
    if os.environ.get("MQTT_SVC_USER") and mqtt.get("host") == os.environ.get("MQTT_SVC_HOST"):
        mqtt["username"] = os.environ["MQTT_SVC_USER"]
        mqtt["password"] = os.environ.get("MQTT_SVC_PASS", "")
    else:
        mqtt.pop("username", None)
        mqtt.pop("password", None)
elif not mqtt.get("password"):
    mqtt.pop("password", None)

influx = cfg.get("influx", {})
if not influx.get("username"):
    influx.pop("username", None)
if not influx.get("password"):
    influx.pop("password", None)

cfg["register_file"] = "/etc/eg4-bridge/doc/eg4_registers.json"

with open("/etc/config.yaml", "w", encoding="utf-8") as f:
    yaml.safe_dump(cfg, f, sort_keys=False)
PY

bashio::log.info "Starting eg4-bridge..."
exec /usr/local/bin/eg4-bridge -c /etc/config.yaml
