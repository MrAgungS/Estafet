# API Contract: Video Processing Platform (Stage 1)

## Conventions

- Base path: `/api/v1`
- Bodies are JSON. Timestamps are UTC, RFC 3339. IDs are UUIDs.
- No authentication (out of scope). Anyone who knows an ID can access it.
- Proposed limits (adjust as needed): max size **500 MiB**; types `video/mp4`, `video/quicktime`, `video/webm`; upload URL lifetime **15 minutes**.

### Error format

```json
{ "error": { "code": "FILE_TOO_LARGE", "message": "File exceeds the 500 MiB limit." } }
```

Clients must branch on `code`, never on `message`. Malformed requests return `400 INVALID_REQUEST`; unexpected failures return `500 INTERNAL_ERROR`.

---

## 1. Create upload session

`POST /uploads`

```json
{ "filename": "holiday.mp4", "size_bytes": 10485760, "content_type": "video/mp4" }
```

**201 Created**

```json
{
  "upload_id": "7f1c2a9e-4b1d-4c55-9a53-0d6f2b7e1a10",
  "upload_url": "https://storage.example.com/uploads/...signature...",
  "method": "PUT",
  "headers": { "Content-Type": "video/mp4" },
  "expires_at": "2026-12-29T10:15:00Z"
}
```

The client uploads the file to `upload_url` with the given method and headers. The server chooses the object key; `filename` is for display only.

| Status | Code | When |
|---|---|---|
| 413 | `FILE_TOO_LARGE` | Declared size exceeds the limit |
| 415 | `UNSUPPORTED_TYPE` | Content type not allowed |

## 2. Confirm upload

`POST /uploads/{upload_id}/confirm` (no body)

**200 OK**

```json
{ "video_id": "c3b8e0d4-91aa-4f0e-8c2b-5a7d9e3f6b21" }
```

**Idempotency:** one session creates at most one video. Repeated or concurrent confirmations return the same `video_id`, even after `expires_at`.

| Status | Code | When | Client action |
|---|---|---|---|
| 404 | `UPLOAD_NOT_FOUND` | Unknown session | Start over |
| 409 | `OBJECT_NOT_UPLOADED` | No file in storage yet | Upload, then confirm again |
| 410 | `UPLOAD_EXPIRED` | Unconfirmed session has expired | Start over |
| 413 | `FILE_TOO_LARGE` | Actual object exceeds the limit | Start over |

The server checks the actual object, not the client's claims. Video content is validated later by the worker.

## 3. Get video status

`GET /videos/{video_id}`

**200 OK**

```json
{
  "video_id": "c3b8e0d4-91aa-4f0e-8c2b-5a7d9e3f6b21",
  "filename": "holiday.mp4",
  "status": "processing",
  "created_at": "2026-12-29T10:02:11Z",
  "jobs": [
    { "resolution": "480p", "status": "completed", "failure_reason": null, "skip_reason": null },
    { "resolution": "720p", "status": "processing", "failure_reason": null, "skip_reason": null }
  ]
}
```

**Job status:** `pending`, `processing`, `completed`, `failed` (permanent), `skipped` (final, target not needed).

**Video status**, derived from its jobs:

| Value | Condition |
|---|---|
| `pending` | All jobs are pending |
| `processing` | At least one job is unfinished, and not all are pending |
| `completed` | All jobs finished; each is `completed` or `skipped` |
| `partially_failed` | All jobs finished; at least one `completed` and at least one `failed` |
| `failed` | All jobs finished; at least one `failed` and none `completed` |

A video can be `completed` with no outputs (all jobs `skipped`). The client must explain this to the user.

**Skip rule** (uses the source's shorter side, so vertical video works):

| Source shorter side | 480p job | 720p job |
|---|---|---|
| 720 or more | runs | runs |
| 480 to 719 | runs | skipped |
| below 480 | skipped | skipped |

Both jobs are created at confirmation. The worker inspects the source and moves unneeded jobs from `processing` to `skipped`.

**Skip reason:** `SOURCE_RESOLUTION_TOO_LOW` or `null`.

**Failure reasons:** `INVALID_VIDEO`, `ATTEMPTS_EXHAUSTED`, or `null`.

| Status | Code | When |
|---|---|---|
| 404 | `VIDEO_NOT_FOUND` | Unknown video |

The client polls every 2–3 seconds and stops at `completed`, `partially_failed`, or `failed`.

## 4. Get download URL

`GET /videos/{video_id}/outputs/{resolution}` where `resolution` is `480p` or `720p`.

**200 OK**

```json
{
  "download_url": "https://storage.example.com/outputs/...signature...",
  "expires_at": "2026-12-29T10:30:00Z"
}
```

| Status | Code | When |
|---|---|---|
| 404 | `VIDEO_NOT_FOUND` | Unknown video |
| 404 | `OUTPUT_NOT_FOUND` | Unsupported resolution |
| 409 | `OUTPUT_NOT_READY` | Job is `pending` or `processing` |
| 409 | `OUTPUT_FAILED` | Job is `failed` |
| 409 | `OUTPUT_SKIPPED` | Job is `skipped` |

---

## Open questions

1. **Progress:** this contract reports status only. Is a percentage per job needed? The project goal says users see progress.
2. **Original file:** when all jobs are skipped, the user gets no download. Should the original be downloadable?
