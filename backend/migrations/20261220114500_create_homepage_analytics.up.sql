SET LOCAL lock_timeout = '5s';

-- Aggregate-friendly events. No IPs or user agents (privacy). UI deferred to a later phase.
CREATE TABLE homepage_analytics (
    id          uuid        NOT NULL DEFAULT gen_random_uuid(),
    homepage_id uuid        NOT NULL,
    event_type  text        NOT NULL,
    created_at  timestamptz NOT NULL DEFAULT now(),
    CONSTRAINT pk_homepage_analytics PRIMARY KEY (id),
    CONSTRAINT fk_homepage_analytics_homepage_id_homepages
        FOREIGN KEY (homepage_id) REFERENCES homepages (id) ON DELETE CASCADE,
    CONSTRAINT ck_homepage_analytics_event_type CHECK (event_type IN ('view', 'shortcut_click', 'search'))
);
CREATE INDEX ix_homepage_analytics_homepage_created ON homepage_analytics (homepage_id, created_at);

GRANT SELECT, INSERT, DELETE ON homepage_analytics TO homepaginator_app;
