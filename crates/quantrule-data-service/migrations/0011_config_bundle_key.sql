-- The bundle is content-addressed by its full hash, not the 48-bit display id.
-- A valid config row carries the wire-form hash; an invalid row has no hash and
-- keeps its body digest id as the only identity it has.
ALTER TABLE catalog.config_bundles ADD COLUMN bundle_key text;

UPDATE catalog.config_bundles b
SET bundle_key = COALESCE(c.config_hash, b.config_id)
FROM catalog.configs c
WHERE c.config_id = b.config_id;

UPDATE catalog.config_bundles SET bundle_key = config_id WHERE bundle_key IS NULL;

ALTER TABLE catalog.config_bundles ALTER COLUMN bundle_key SET NOT NULL;

ALTER TABLE catalog.config_bundles DROP CONSTRAINT config_bundles_pkey;
ALTER TABLE catalog.config_bundles ADD PRIMARY KEY (bundle_key);
