SET LOCAL lock_timeout = '5s';

CREATE TABLE homepages (
    id                      uuid        NOT NULL DEFAULT gen_random_uuid(),
    user_id                 uuid        NOT NULL,
    name                    text        NOT NULL,
    slug                    text,
    description             text,
    status                  text        NOT NULL DEFAULT 'draft',
    visibility              text        NOT NULL DEFAULT 'private',
    is_default              boolean     NOT NULL DEFAULT false,
    draft_configuration     jsonb       NOT NULL,
    draft_revision          bigint      NOT NULL DEFAULT 0,
    published_configuration jsonb,
    published_version_id    uuid,
    published_revision      bigint,
    schema_version          integer     NOT NULL,
    published_at            timestamptz,
    created_at              timestamptz NOT NULL DEFAULT now(),
    updated_at              timestamptz NOT NULL DEFAULT now(),
    deleted_at              timestamptz,
    CONSTRAINT pk_homepages PRIMARY KEY (id),
    CONSTRAINT fk_homepages_user_id_users FOREIGN KEY (user_id) REFERENCES users (id) ON DELETE CASCADE,
    CONSTRAINT ck_homepages_status CHECK (status IN ('draft', 'published', 'archived')),
    CONSTRAINT ck_homepages_visibility CHECK (visibility IN ('public', 'unlisted', 'private')),
    CONSTRAINT ck_homepages_name_length CHECK (char_length(name) BETWEEN 1 AND 100),
    CONSTRAINT ck_homepages_description_length CHECK (description IS NULL OR char_length(description) <= 500),
    CONSTRAINT ck_homepages_slug_format CHECK (slug IS NULL OR (slug = lower(slug) AND slug ~ '^[a-z0-9](?:[a-z0-9-]{1,62}[a-z0-9])$')),
    CONSTRAINT ck_homepages_draft_configuration_object CHECK (jsonb_typeof(draft_configuration) = 'object'),
    CONSTRAINT ck_homepages_draft_configuration_size CHECK (octet_length(draft_configuration::text) <= 262144),
    CONSTRAINT ck_homepages_schema_version_matches CHECK (schema_version = (draft_configuration->>'schema_version')::int),
    CONSTRAINT ck_homepages_draft_revision_nonnegative CHECK (draft_revision >= 0)
);

CREATE INDEX ix_homepages_user_id ON homepages (user_id);
CREATE INDEX ix_homepages_user_updated ON homepages (user_id, updated_at DESC, id DESC) WHERE deleted_at IS NULL;
CREATE UNIQUE INDEX uq_homepages_user_default ON homepages (user_id) WHERE is_default AND deleted_at IS NULL;
CREATE UNIQUE INDEX uq_homepages_slug ON homepages (slug) WHERE slug IS NOT NULL AND deleted_at IS NULL;
CREATE INDEX ix_homepages_public_default ON homepages (user_id)
    WHERE is_default AND status = 'published' AND visibility <> 'private' AND deleted_at IS NULL;

CREATE TRIGGER trg_homepages_updated_at BEFORE UPDATE ON homepages
    FOR EACH ROW EXECUTE FUNCTION set_updated_at();

-- Immutable published snapshots.
CREATE TABLE homepage_versions (
    id             uuid        NOT NULL DEFAULT gen_random_uuid(),
    homepage_id    uuid        NOT NULL,
    version_number integer     NOT NULL,
    configuration  jsonb       NOT NULL,
    schema_version integer     NOT NULL,
    published_by   uuid,
    created_at     timestamptz NOT NULL DEFAULT now(),
    CONSTRAINT pk_homepage_versions PRIMARY KEY (id),
    CONSTRAINT fk_homepage_versions_homepage_id_homepages
        FOREIGN KEY (homepage_id) REFERENCES homepages (id) ON DELETE CASCADE,
    CONSTRAINT fk_homepage_versions_published_by_users
        FOREIGN KEY (published_by) REFERENCES users (id) ON DELETE SET NULL,
    CONSTRAINT uq_homepage_versions_homepage_number UNIQUE (homepage_id, version_number),
    CONSTRAINT ck_homepage_versions_version_number_positive CHECK (version_number >= 1)
);
CREATE INDEX ix_homepage_versions_published_by ON homepage_versions (published_by);

-- Circular FK, added once both tables exist.
ALTER TABLE homepages
    ADD CONSTRAINT fk_homepages_published_version_id_homepage_versions
    FOREIGN KEY (published_version_id) REFERENCES homepage_versions (id) ON DELETE SET NULL;
CREATE INDEX ix_homepages_published_version_id ON homepages (published_version_id);

ALTER TABLE homepages ADD CONSTRAINT ck_homepages_published_requires_snapshot CHECK (
    status <> 'published'
    OR (published_configuration IS NOT NULL AND published_at IS NOT NULL AND published_version_id IS NOT NULL)
);

GRANT SELECT, INSERT, UPDATE, DELETE ON homepages TO homepaginator_app;
GRANT SELECT, INSERT, DELETE ON homepage_versions TO homepaginator_app;
