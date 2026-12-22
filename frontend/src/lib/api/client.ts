/**
 * Browser API client. Calls the same-origin BFF proxy (/api/...), which attaches the session
 * server-side. Never talks to the Rust API origin directly.
 */
import { ApiError, toApiError } from './errors.ts';
import type { Asset, ConfigurationResponse, Homepage, Version } from '#lib/types/api.ts';

async function request<T>(
	method: string,
	path: string,
	body?: unknown,
	headers: Record<string, string> = {}
): Promise<{ data: T; res: Response }> {
	const init: RequestInit = { method, headers: { accept: 'application/json', ...headers } };
	if (body instanceof FormData) init.body = body;
	else if (body !== undefined) {
		init.body = JSON.stringify(body);
		(init.headers as Record<string, string>)['content-type'] = 'application/json';
	}
	let res: Response;
	try {
		res = await fetch(`/api/${path}`, init);
	} catch {
		throw ApiError.network();
	}
	if (!res.ok) throw await toApiError(res);
	const data = res.status === 204 ? (undefined as T) : ((await res.json()) as T);
	return { data, res };
}

export const apiClient = {
	getConfiguration: (id: string) =>
		request<ConfigurationResponse>('GET', `homepages/${id}/configuration`).then((r) => r.data),
	saveConfiguration: (id: string, configuration: unknown, revision: number) =>
		request<ConfigurationResponse>('PUT', `homepages/${id}/configuration`, configuration, {
			'if-match': `"${revision}"`
		}).then((r) => r.data),
	getHomepage: (id: string) => request<Homepage>('GET', `homepages/${id}`).then((r) => r.data),
	updateHomepage: (id: string, patch: Record<string, unknown>) =>
		request<Homepage>('PATCH', `homepages/${id}`, patch).then((r) => r.data),
	publish: (id: string, expectedRevision?: number) =>
		request<Homepage>(
			'POST',
			`homepages/${id}/publish`,
			expectedRevision === undefined ? {} : { expected_revision: expectedRevision }
		).then((r) => r.data),
	unpublish: (id: string) =>
		request<Homepage>('POST', `homepages/${id}/unpublish`).then((r) => r.data),
	duplicate: (id: string, name?: string) =>
		request<Homepage>('POST', `homepages/${id}/duplicate`, name ? { name } : {}).then(
			(r) => r.data
		),
	versions: (id: string) =>
		request<{ items: Version[] }>('GET', `homepages/${id}/versions`).then((r) => r.data.items),
	versionConfiguration: (id: string, versionId: string) =>
		request<{ id: string; configuration: unknown }>(
			'GET',
			`homepages/${id}/versions/${versionId}`
		).then((r) => r.data.configuration),
	restoreVersion: (id: string, versionId: string) =>
		request<ConfigurationResponse>('POST', `homepages/${id}/versions/${versionId}/restore`).then(
			(r) => r.data
		),
	previewToken: (id: string) =>
		request<{ token: string; expires_at: string }>('POST', `homepages/${id}/preview`).then(
			(r) => r.data
		),
	uploadAsset: (file: File) => {
		const fd = new FormData();
		fd.append('file', file);
		return request<Asset>('POST', 'assets/upload', fd).then((r) => r.data);
	},
	listAssets: (kind: 'upload' | 'favicon' = 'upload') =>
		request<{ items: Asset[] }>('GET', `assets?kind=${kind}`).then((r) => r.data.items),
	deleteAsset: (id: string) => request<void>('DELETE', `assets/${id}`).then(() => undefined),
	fetchFavicon: (url: string) =>
		request<Asset>('POST', 'assets/favicon', { url }).then((r) => r.data),
	setPreference: (key: string, value: unknown) =>
		request<void>('PUT', `users/me/preferences/${key}`, { value }).then(() => undefined)
};

export const homepageApi = {
	create: (body: { name: string; description?: string; starter?: boolean }) =>
		request<Homepage>('POST', 'homepages', body).then((r) => r.data),
	fromTemplate: (templateId: string, name?: string) =>
		request<Homepage>('POST', `homepages/from-template/${templateId}`, name ? { name } : {}).then(
			(r) => r.data
		),
	remove: (id: string) => request<void>('DELETE', `homepages/${id}`).then(() => undefined)
};
