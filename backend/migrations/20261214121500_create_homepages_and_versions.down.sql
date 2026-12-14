SET LOCAL lock_timeout = '5s';
ALTER TABLE homepages DROP CONSTRAINT fk_homepages_published_version_id_homepage_versions;
DROP TABLE homepage_versions;
DROP TABLE homepages;
