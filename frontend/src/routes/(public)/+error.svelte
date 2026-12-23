<script lang="ts">
	import { page } from '$app/state';
</script>

<svelte:head>
	<title>{page.status === 404 ? 'Homepage not found' : 'Something went wrong'}</title>
	<meta name="robots" content="noindex" />
</svelte:head>

<main class="err">
	<p class="code">{page.status}</p>
	<h1>{page.status === 404 ? 'This homepage isn’t available' : 'Something went wrong'}</h1>
	<p>{page.error?.message}</p>
	<a href="/">Create your own homepage →</a>
	{#if page.error?.requestId}<p class="rid">Reference: {page.error.requestId}</p>{/if}
</main>

<style>
	.err {
		min-height: 100dvh;
		display: grid;
		place-content: center;
		gap: 0.5rem;
		padding: 2rem;
		text-align: center;
		font-family: ui-sans-serif, system-ui, sans-serif;
		background: #0f1117;
		color: #e9eaf0;
	}
	.code {
		margin: 0;
		font-size: 3rem;
		font-weight: 700;
		color: #7c9cff;
	}
	h1 {
		margin: 0;
		font-size: 1.4rem;
	}
	p {
		margin: 0;
		color: #a3a7b7;
	}
	a {
		margin-top: 1rem;
		color: #7c9cff;
	}
	.rid {
		font-size: 0.75rem;
	}
</style>
