/**
 * Lazy Monaco loader. Only imported when the Custom HTML editor opens, so Monaco never ships
 * in the dashboard, the editor's initial bundle, or any public page.
 */
export type Monaco = typeof import('monaco-editor');

let promise: Promise<Monaco> | null = null;

export function loadMonaco(): Promise<Monaco> {
	promise ??= (async () => {
		const [monaco, EditorWorker, CssWorker, HtmlWorker] = await Promise.all([
			import('monaco-editor'),
			import('monaco-editor/editor/editor.worker?worker'),
			import('monaco-editor/language/css/css.worker?worker'),
			import('monaco-editor/language/html/html.worker?worker')
		]);
		(self as unknown as { MonacoEnvironment: unknown }).MonacoEnvironment = {
			getWorker(_id: string, label: string) {
				if (label === 'css') return new CssWorker.default();
				if (label === 'html') return new HtmlWorker.default();
				return new EditorWorker.default();
			}
		};
		return monaco;
	})();
	return promise;
}
