SET LOCAL lock_timeout = '5s';

-- Metadata only; binaries live in object storage.
CREATE TABLE homepage_assets (
    id                uuid        NOT NULL DEFAULT gen_random_uuid(),
    user_id           uuid        NOT NULL,
    homepage_id       uuid,
    kind              text        NOT NULL DEFAULT 'upload',
    storage_key       text        NOT NULL,
    original_filename text        NOT NULL,
    content_type      text        NOT NULL,
    file_size         bigint      NOT NULL,
    width             integer,
    height            integer,
    sha256            text        NOT NULL,
    created_at        timestamptz NOT NULL DEFAULT now(),
    CONSTRAINT pk_homepage_assets PRIMARY KEY (id),
    CONSTRAINT fk_homepage_assets_user_id_users FOREIGN KEY (user_id) REFERENCES users (id) ON DELETE CASCADE,
    CONSTRAINT fk_homepage_assets_homepage_id_homepages
        FOREIGN KEY (homepage_id) REFERENCES homepages (id) ON DELETE SET NULL,
    CONSTRAINT uq_homepage_assets_storage_key UNIQUE (storage_key),
    CONSTRAINT ck_homepage_assets_kind CHECK (kind IN ('upload', 'favicon')),
    CONSTRAINT ck_homepage_assets_content_type CHECK (content_type IN ('image/png', 'image/jpeg', 'image/webp', 'image/gif')),
    CONSTRAINT ck_homepage_assets_file_size CHECK (file_size > 0 AND file_size <= 10485760),
    CONSTRAINT ck_homepage_assets_original_filename_length CHECK (char_length(original_filename) BETWEEN 1 AND 255),
    CONSTRAINT ck_homepage_assets_sha256_format CHECK (sha256 ~ '^[0-9a-f]{64}$')
);
CREATE INDEX ix_homepage_assets_user_created ON homepage_assets (user_id, created_at DESC);
CREATE INDEX ix_homepage_assets_homepage_id ON homepage_assets (homepage_id);

-- Storage objects whose rows were deleted; a sweeper deletes them from object storage.
CREATE TABLE asset_deletions (
    storage_key text        NOT NULL,
    queued_at   timestamptz NOT NULL DEFAULT now(),
    CONSTRAINT pk_asset_deletions PRIMARY KEY (storage_key)
);

GRANT SELECT, INSERT, UPDATE, DELETE ON homepage_assets TO homepaginator_app;
GRANT SELECT, INSERT, DELETE ON asset_deletions TO homepaginator_app;
