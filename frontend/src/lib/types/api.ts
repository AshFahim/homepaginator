/** DTOs returned by the Rust API (`backend/src/schemas/dto.rs`). Keep in sync. */

export interface User {
	id: string;
	email: string;
	username: string;
	display_name: string;
	avatar_url: string | null;
	created_at: string;
}

export interface SessionResponse {
	token: string;
	expires_at: string;
	user: User;
}

export type HomepageStatus = 'draft' | 'published' | 'archived';
export type Visibility = 'public' | 'unlisted' | 'private';

export interface Homepage {
	id: string;
	name: string;
	slug: string | null;
	description: string | null;
	status: HomepageStatus;
	visibility: Visibility;
	is_default: boolean;
	draft_revision: number;
	published_revision: number | null;
	published_version_id: string | null;
	has_unpublished_changes: boolean;
	schema_version: number;
	published_at: string | null;
	created_at: string;
	updated_at: string;
}

export interface HomepageList {
	items: Homepage[];
	next_cursor: string | null;
	counts: { total: number; published: number };
}

export interface ConfigurationResponse {
	configuration: unknown;
	draft_revision: number;
	schema_version: number;
}

export interface Version {
	id: string;
	version_number: number;
	schema_version: number;
	created_at: string;
	is_current: boolean;
}

export interface Template {
	id: string;
	name: string;
	slug: string;
	description: string | null;
	category: string;
	preview_image: string | null;
	configuration: unknown;
	created_at: string;
}

export interface Asset {
	id: string;
	kind: 'upload' | 'favicon';
	url: string;
	original_filename: string;
	content_type: string;
	file_size: number;
	width: number | null;
	height: number | null;
	created_at: string;
}

export interface PublicHomepage {
	homepage_id: string;
	version_id: string;
	name: string;
	description: string | null;
	visibility: Visibility;
	indexable: boolean;
	published_at: string | null;
	owner: { username: string; display_name: string };
	configuration: unknown;
}

export interface Violation {
	path: string;
	code: string;
	message: string;
}

export interface ErrorEnvelope {
	error: { code: string; message: string; request_id?: string | null; details?: unknown };
}
