SET LOCAL lock_timeout = '5s';

CREATE TABLE user_preferences (
    id               uuid        NOT NULL DEFAULT gen_random_uuid(),
    user_id          uuid        NOT NULL,
    preference_key   text        NOT NULL,
    preference_value jsonb       NOT NULL,
    updated_at       timestamptz NOT NULL DEFAULT now(),
    CONSTRAINT pk_user_preferences PRIMARY KEY (id),
    CONSTRAINT fk_user_preferences_user_id_users FOREIGN KEY (user_id) REFERENCES users (id) ON DELETE CASCADE,
    CONSTRAINT uq_user_preferences_user_key UNIQUE (user_id, preference_key),
    CONSTRAINT ck_user_preferences_key_format CHECK (preference_key ~ '^[a-z][a-z0-9_.]{0,63}$'),
    CONSTRAINT ck_user_preferences_value_size CHECK (octet_length(preference_value::text) <= 4096)
);

CREATE TRIGGER trg_user_preferences_updated_at BEFORE UPDATE ON user_preferences
    FOR EACH ROW EXECUTE FUNCTION set_updated_at();

GRANT SELECT, INSERT, UPDATE, DELETE ON user_preferences TO homepaginator_app;
