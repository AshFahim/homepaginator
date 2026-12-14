SET LOCAL lock_timeout = '5s';
REVOKE SELECT ON _sqlx_migrations FROM homepaginator_app;
DROP TABLE sessions;
DROP TABLE users;
DROP FUNCTION set_updated_at();
