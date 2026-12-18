SET LOCAL lock_timeout = '5s';

CREATE TABLE templates (
    id             uuid        NOT NULL DEFAULT gen_random_uuid(),
    name           text        NOT NULL,
    slug           text        NOT NULL,
    description    text,
    category       text        NOT NULL,
    preview_image  text,
    configuration  jsonb       NOT NULL,
    schema_version integer     NOT NULL,
    is_public      boolean     NOT NULL DEFAULT true,
    created_at     timestamptz NOT NULL DEFAULT now(),
    updated_at     timestamptz NOT NULL DEFAULT now(),
    CONSTRAINT pk_templates PRIMARY KEY (id),
    CONSTRAINT uq_templates_slug UNIQUE (slug),
    CONSTRAINT ck_templates_category CHECK (category IN ('minimal', 'productivity', 'developer', 'creative', 'personal')),
    CONSTRAINT ck_templates_name_length CHECK (char_length(name) BETWEEN 1 AND 100),
    CONSTRAINT ck_templates_schema_version_matches CHECK (schema_version = (configuration->>'schema_version')::int)
);
CREATE INDEX ix_templates_public_category ON templates (is_public, category);

CREATE TRIGGER trg_templates_updated_at BEFORE UPDATE ON templates
    FOR EACH ROW EXECUTE FUNCTION set_updated_at();

GRANT SELECT ON templates TO homepaginator_app;
