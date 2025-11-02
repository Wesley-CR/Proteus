# Proteus Plugin API

## Endpoint
```
POST http://127.0.0.1:6969/update
Content-Type: application/json
```

## Request Body
```json
{
  "details": "Optional string",
  "state": "Optional string",
  "large_image_key": "Optional string",
  "large_image_text": "Optional string",
  "small_image_key": "Optional string",
  "small_image_text": "Optional string",
  "sticky": false
}
```

All fields are optional.

## Sticky Mode
- `sticky: false` (default) - Presence changes when switching windows
- `sticky: true` - Presence persists across window changes until cleared

## Examples

**Normal update:**
```bash
curl -X POST http://127.0.0.1:6969/update \
  -H "Content-Type: application/json" \
  -d '{"details": "Working on code", "state": "main.rs"}'
```

**Sticky session (e.g., timer/focus mode):**
```bash
curl -X POST http://127.0.0.1:6969/update \
  -H "Content-Type: application/json" \
  -d '{"details": "Focus Session", "state": "25:00", "sticky": true}'
```

**Clear plugin data:**
```bash
curl -X POST http://127.0.0.1:6969/update \
  -H "Content-Type: application/json" \
  -d '{}'
```

## Response
```json
{"status": "ok"}
```
