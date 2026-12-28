CREATE TABLE organizations (
    id BIGSERIAL PRIMARY KEY,
    name TEXT NOT NULL UNIQUE,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

CREATE TABLE users (
    id BIGSERIAL PRIMARY KEY,
    email TEXT NOT NULL UNIQUE,
    password_hash TEXT NOT NULL,
    username TEXT NOT NULL,
    is_active BOOL NOT NULL DEFAULT TRUE,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    organization_id BIGINT NOT NULL,
    last_seen TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

CREATE TABLE user_role (
    id BIGSERIAL PRIMARY KEY,
    name TEXT NOT NULL,
    detail TEXT NOT NULL,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    creator_id BIGINT NOT NULL,
    organization_id BIGINT NOT NULL
);

CREATE TABLE project_users (
    id BIGSERIAL PRIMARY KEY,
    user_id BIGINT NOT NULL,
    project_id BIGINT NOT NULL,
    user_role_id BIGINT NOT NULL
);

CREATE TABLE projects (
    id BIGSERIAL PRIMARY KEY,
    name TEXT NOT NULL,
    template_id BIGINT NOT NULL,
    organization_id BIGINT NOT NULL
);

CREATE TABLE templates (
    id BIGSERIAL PRIMARY KEY,
    name TEXT NOT NULL
);

CREATE TABLE tasks (
    id BIGSERIAL PRIMARY KEY,
    title TEXT NOT NULL,
    body TEXT NOT NULL DEFAULT '',
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    project_id BIGINT NOT NULL,
    creator_id BIGINT NOT NULL,
    assignee_id BIGINT NOT NULL,
    type_id BIGINT NOT NULL
);

CREATE TABLE task_types (
    id BIGSERIAL PRIMARY KEY,
    description TEXT NOT NULL,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    creator_id BIGINT NOT NULL
);

ALTER TABLE users ADD CONSTRAINT fk_users_organizations FOREIGN KEY (organization_id) REFERENCES organizations(id);

ALTER TABLE user_role ADD CONSTRAINT fk_user_role_organizations FOREIGN KEY (organization_id) REFERENCES organizations(id);

ALTER TABLE user_role ADD CONSTRAINT fk_user_role_users FOREIGN KEY (creator_id) REFERENCES users(id);

ALTER TABLE projects ADD CONSTRAINT fk_projects_organizations FOREIGN KEY (organization_id) REFERENCES organizations(id);

ALTER TABLE projects ADD CONSTRAINT fk_projects_template FOREIGN KEY (template_id) REFERENCES templates(id);

ALTER TABLE project_users ADD CONSTRAINT fk_project_users_user_role FOREIGN KEY (user_role_id) REFERENCES user_role(id);

ALTER TABLE project_users ADD CONSTRAINT fk_project_users_users FOREIGN KEY (user_id) REFERENCES users(id);

ALTER TABLE project_users ADD CONSTRAINT fk_project_users_projects FOREIGN KEY (project_id) REFERENCES projects(id);

ALTER TABLE tasks ADD CONSTRAINT fk_tasks_projects FOREIGN KEY (project_id) REFERENCES projects(id);

ALTER TABLE tasks ADD CONSTRAINT fk_tasks_users_creator FOREIGN KEY (creator_id) REFERENCES users(id);

ALTER TABLE tasks ADD CONSTRAINT fk_tasks_users_assignee FOREIGN KEY (assignee_id) REFERENCES users(id);

ALTER TABLE tasks ADD CONSTRAINT fk_tasks_task_type FOREIGN KEY (type_id) REFERENCES task_types(id);

ALTER TABLE task_types ADD CONSTRAINT fk_task_types_users FOREIGN KEY (creator_id) REFERENCES users(id);
