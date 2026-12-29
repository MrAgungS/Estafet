CREATE TABLE videos (
    id           uuid PRIMARY KEY DEFAULT gen_random_uuid(),
    filename     text NOT NULL,
    source_key   text NOT NULL UNIQUE,
    source_size  bigint NOT NULL CHECK (source_size > 0),
    width        integer CHECK (width > 0),
    height       integer CHECK (height > 0),
    duration_ms  bigint CHECK (duration_ms > 0),
    created_at   timestamptz NOT NULL DEFAULT now()
);

CREATE TABLE upload_sessions (
    id             uuid PRIMARY KEY DEFAULT gen_random_uuid(),
    object_key     text NOT NULL UNIQUE,
    filename       text NOT NULL,
    content_type   text NOT NULL,
    declared_size  bigint NOT NULL CHECK (declared_size > 0),
    status         text NOT NULL DEFAULT 'pending'
                   CHECK (status IN ('pending', 'confirmed')),
    video_id       uuid UNIQUE REFERENCES videos (id),
    expires_at     timestamptz NOT NULL,
    created_at     timestamptz NOT NULL DEFAULT now(),
    CHECK ((status = 'confirmed') = (video_id IS NOT NULL))
);

CREATE TABLE jobs (
    id                uuid PRIMARY KEY DEFAULT gen_random_uuid(),
    video_id          uuid NOT NULL REFERENCES videos (id),
    resolution        integer NOT NULL CHECK (resolution IN (480, 720)),
    status            text NOT NULL DEFAULT 'pending'
                      CHECK (status IN ('pending', 'processing', 'completed', 'failed', 'skipped')),
    attempt_count     integer NOT NULL DEFAULT 0 CHECK (attempt_count >= 0),
    max_attempts      integer NOT NULL DEFAULT 3 CHECK (max_attempts > 0),
    generation        integer NOT NULL DEFAULT 0 CHECK (generation >= 0),
    lease_owner       text,
    lease_expires_at  timestamptz,
    available_at      timestamptz NOT NULL DEFAULT now(),
    output_key        text UNIQUE,
    output_size       bigint CHECK (output_size > 0),
    failure_reason    text CHECK (failure_reason IN ('INVALID_VIDEO', 'ATTEMPTS_EXHAUSTED')),
    skip_reason       text CHECK (skip_reason IN ('SOURCE_RESOLUTION_TOO_LOW')),
    created_at        timestamptz NOT NULL DEFAULT now(),
    updated_at        timestamptz NOT NULL DEFAULT now(),
    UNIQUE (video_id, resolution),
    CHECK (attempt_count <= max_attempts),
    CHECK ((status = 'processing') = (lease_owner IS NOT NULL)),
    CHECK ((status = 'processing') = (lease_expires_at IS NOT NULL)),
    CHECK ((status = 'completed') = (output_key IS NOT NULL)),
    CHECK ((status = 'completed') = (output_size IS NOT NULL)),
    CHECK ((status = 'failed') = (failure_reason IS NOT NULL)),
    CHECK ((status = 'skipped') = (skip_reason IS NOT NULL))
);

CREATE TABLE job_attempts (
    id            uuid PRIMARY KEY DEFAULT gen_random_uuid(),
    job_id        uuid NOT NULL REFERENCES jobs (id),
    generation    integer NOT NULL CHECK (generation > 0),
    worker_id     text NOT NULL,
    started_at    timestamptz NOT NULL DEFAULT now(),
    ended_at      timestamptz,
    outcome       text CHECK (outcome IN ('completed', 'skipped', 'error', 'lease_expired')),
    error_detail  text,
    output_key    text UNIQUE,
    UNIQUE (job_id, generation),
    CHECK ((ended_at IS NULL) = (outcome IS NULL))
);

CREATE INDEX jobs_claimable_idx ON jobs (available_at) WHERE status = 'pending';
CREATE INDEX jobs_expired_lease_idx ON jobs (lease_expires_at) WHERE status = 'processing';
