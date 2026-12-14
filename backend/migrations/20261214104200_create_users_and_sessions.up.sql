SET LOCAL lock_timeout = '5s';

-- Shared trigger function for updated_at (dropped only by this migration's down file).
CREATE FUNCTION set_updated_at() RETURNS trigger
LANGUAGE plpgsql AS $$
BEGIN
    NEW.updated_at = now();
    RETURN NEW;
END $$;

CREATE TABLE users (
    id            uuid        NOT NULL DEFAULT gen_random_uuid(),
    email         text        NOT NULL,
    password_hash text        NOT NULL,
    username      text        NOT NULL,
    display_name  text        NOT NULL,
    avatar_url    text,
    created_at    timestamptz NOT NULL DEFAULT now(),
    updated_at    timestamptz NOT NULL DEFAULT now(),
    deleted_at    timestamptz,
    CONSTRAINT pk_users PRIMARY KEY (id),
    CONSTRAINT ck_users_email_lowercase CHECK (email = lower(email)),
    CONSTRAINT ck_users_email_format CHECK (char_length(email) BETWEEN 3 AND 254 AND email ~ '^[^@\s]+@[^@\s]+$'),
    CONSTRAINT ck_users_username_lowercase CHECK (username = lower(username)),
    CONSTRAINT ck_users_username_format CHECK (username ~ '^[a-z0-9](?:[a-z0-9-]{1,30}[a-z0-9])$'),
    CONSTRAINT ck_users_display_name_length CHECK (char_length(display_name) BETWEEN 1 AND 80),
    CONSTRAINT ck_users_avatar_url_length CHECK (avatar_url IS NULL OR char_length(avatar_url) <= 2048),
    CONSTRAINT ck_users_password_hash_format CHECK (password_hash LIKE '$argon2id$%')
);

-- Case-insensitive uniqueness among non-deleted users (values are forced lowercase above).
CREATE UNIQUE INDEX uq_users_email ON users (email) WHERE deleted_at IS NULL;
CREATE UNIQUE INDEX uq_users_username ON users (username) WHERE deleted_at IS NULL;

CREATE TRIGGER trg_users_updated_at BEFORE UPDATE ON users
    FOR EACH ROW EXECUTE FUNCTION set_updated_at();

CREATE TABLE sessions (
    id           uuid        NOT NULL DEFAULT gen_random_uuid(),
    user_id      uuid        NOT NULL,
    token_hash   bytea       NOT NULL,
    user_agent   text,
    created_at   timestamptz NOT NULL DEFAULT now(),
    last_seen_at timestamptz NOT NULL DEFAULT now(),
    expires_at   timestamptz NOT NULL,
    CONSTRAINT pk_sessions PRIMARY KEY (id),
    CONSTRAINT fk_sessions_user_id_users FOREIGN KEY (user_id) REFERENCES users (id) ON DELETE CASCADE,
    CONSTRAINT uq_sessions_token_hash UNIQUE (token_hash),
    CONSTRAINT ck_sessions_token_hash_length CHECK (octet_length(token_hash) = 32),
    CONSTRAINT ck_sessions_user_agent_length CHECK (user_agent IS NULL OR char_length(user_agent) <= 256)
);
CREATE INDEX ix_sessions_user_id ON sessions (user_id);
CREATE INDEX ix_sessions_expires_at ON sessions (expires_at);

GRANT SELECT, INSERT, UPDATE, DELETE ON users TO homepaginator_app;
GRANT SELECT, INSERT, UPDATE, DELETE ON sessions TO homepaginator_app;
-- Readiness check reads applied migrations.
GRANT SELECT ON _sqlx_migrations TO homepaginator_app;
