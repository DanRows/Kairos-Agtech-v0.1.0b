-- Multi-rol Fase 2
-- 1) Entidades mínimas: consumers y transporters
-- 2) refresh_tokens: agregar columna role y eliminar FK a producers
-- 3) auth_events: eliminar FK a producers (soporta cualquier actor)

-- 1) Tablas básicas
CREATE TABLE IF NOT EXISTS consumers (
    id UUID PRIMARY KEY DEFAULT uuid_generate_v4(),
    full_name TEXT NOT NULL CHECK (length(full_name) >= 2),
    email TEXT NOT NULL UNIQUE CHECK (email ~* '^[A-Za-z0-9._%+-]+@[A-Za-z0-9.-]+\.[A-Za-z]{2,}$'),
    password_hash TEXT NOT NULL CHECK (length(password_hash) >= 32),
    phone TEXT CHECK (phone IS NULL OR phone ~ '^\+?[1-9]\d{1,14}$'),
    language_preference language_enum NOT NULL DEFAULT 'es',
    is_active BOOLEAN NOT NULL DEFAULT true,
    email_verified BOOLEAN NOT NULL DEFAULT false,
    created_at TIMESTAMPTZ NOT NULL DEFAULT CURRENT_TIMESTAMP,
    updated_at TIMESTAMPTZ NOT NULL DEFAULT CURRENT_TIMESTAMP
);

CREATE TABLE IF NOT EXISTS transporters (
    id UUID PRIMARY KEY DEFAULT uuid_generate_v4(),
    full_name TEXT NOT NULL CHECK (length(full_name) >= 2),
    email TEXT NOT NULL UNIQUE CHECK (email ~* '^[A-Za-z0-9._%+-]+@[A-Za-z0-9.-]+\.[A-Za-z]{2,}$'),
    password_hash TEXT NOT NULL CHECK (length(password_hash) >= 32),
    phone TEXT CHECK (phone IS NULL OR phone ~ '^\+?[1-9]\d{1,14}$'),
    language_preference language_enum NOT NULL DEFAULT 'es',
    is_active BOOLEAN NOT NULL DEFAULT true,
    email_verified BOOLEAN NOT NULL DEFAULT false,
    created_at TIMESTAMPTZ NOT NULL DEFAULT CURRENT_TIMESTAMP,
    updated_at TIMESTAMPTZ NOT NULL DEFAULT CURRENT_TIMESTAMP
);

-- Triggers de updated_at
DO $$
BEGIN
    IF NOT EXISTS (
        SELECT 1 FROM pg_trigger WHERE tgname = 'update_consumers_timestamp'
    ) THEN
        CREATE TRIGGER update_consumers_timestamp
            BEFORE UPDATE ON consumers
            FOR EACH ROW EXECUTE FUNCTION update_timestamp();
    END IF;
END$$;

DO $$
BEGIN
    IF NOT EXISTS (
        SELECT 1 FROM pg_trigger WHERE tgname = 'update_transporters_timestamp'
    ) THEN
        CREATE TRIGGER update_transporters_timestamp
            BEFORE UPDATE ON transporters
            FOR EACH ROW EXECUTE FUNCTION update_timestamp();
    END IF;
END$$;

-- 2) refresh_tokens: agregar columna role y quitar FK
ALTER TABLE refresh_tokens ADD COLUMN IF NOT EXISTS role TEXT NOT NULL DEFAULT 'producer';
-- Quitar la FK a producers si existe
DO $$
BEGIN
    IF EXISTS (
        SELECT 1 FROM information_schema.table_constraints
        WHERE constraint_type = 'FOREIGN KEY'
          AND table_name = 'refresh_tokens'
          AND constraint_name = 'refresh_tokens_user_id_fkey'
    ) THEN
        ALTER TABLE refresh_tokens DROP CONSTRAINT refresh_tokens_user_id_fkey;
    END IF;
END$$;

-- 3) auth_events: quitar FK a producers para permitir otros actores
DO $$
BEGIN
    IF EXISTS (
        SELECT 1 FROM information_schema.table_constraints
        WHERE constraint_type = 'FOREIGN KEY'
          AND table_name = 'auth_events'
          AND constraint_name = 'auth_events_user_id_fkey'
    ) THEN
        ALTER TABLE auth_events DROP CONSTRAINT auth_events_user_id_fkey;
    END IF;
END$$;


