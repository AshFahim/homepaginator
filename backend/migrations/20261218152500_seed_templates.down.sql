SET LOCAL lock_timeout = '5s';
DELETE FROM templates WHERE slug IN ('minimal-focus', 'developer-hub', 'productivity-dashboard', 'creative-studio', 'personal-start');
