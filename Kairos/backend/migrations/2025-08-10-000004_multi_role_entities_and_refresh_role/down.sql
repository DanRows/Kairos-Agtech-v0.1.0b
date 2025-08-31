-- Revert multi-rol Fase 2
DROP TRIGGER IF EXISTS update_transporters_timestamp ON transporters;
DROP TRIGGER IF EXISTS update_consumers_timestamp ON consumers;

DROP TABLE IF EXISTS transporters;
DROP TABLE IF EXISTS consumers;

-- Intentar restaurar FK en auth_events y refresh_tokens si las tablas existen
-- Nota: no se puede garantizar su restablecimiento sin conocer el estado previo

ALTER TABLE refresh_tokens DROP COLUMN IF EXISTS role;


