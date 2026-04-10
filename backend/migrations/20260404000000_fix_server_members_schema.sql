CREATE TYPE server_role AS ENUM ('owner', 'admin', 'member');

ALTER TABLE server_members DROP COLUMN role_id;
ALTER TABLE server_members ADD COLUMN role server_role NOT NULL DEFAULT 'member';

DROP TABLE roles;

ALTER TABLE server_members DROP COLUMN id;
ALTER TABLE server_members ADD PRIMARY KEY (user_id, server_id);

CREATE UNIQUE INDEX one_owner_per_server
ON server_members (server_id)
WHERE role = 'owner';

ALTER TABLE invitations ADD COLUMN expires_at TIMESTAMPTZ NOT NULL;

ALTER TABLE servers DROP COLUMN owner_id;