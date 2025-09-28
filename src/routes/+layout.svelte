<script lang="ts">
	import '../app.css';
	import { onMount, onDestroy } from 'svelte';
	import { goto } from '$app/navigation';
	import { page } from '$app/stores';
	import { globalShortcuts, commonShortcuts } from '$lib/utils/shortcuts';
	import HelpModal from '$lib/components/HelpModal.svelte';

	let showHelp = false;

	onMount(() => {
		// Register global shortcuts
		globalShortcuts.register({
			...commonShortcuts.help,
			handler: () => showHelp = true
		});

		globalShortcuts.register({
			...commonShortcuts.escape,
			handler: () => {
				if (showHelp) {
					showHelp = false;
				}
			}
		});

		// Start listening for shortcuts
		globalShortcuts.startListening();
	});

	onDestroy(() => {
		globalShortcuts.stopListening();
	});
</script>

<svelte:head>
	<title>Basic Trading Journal</title>
	<meta name="description" content="Local-first trading journal for tracking trades, performance, and learning from mistakes" />
</svelte:head>

<!-- Skip to content link for accessibility -->
<a href="#main-content" class="sr-only focus:not-sr-only focus:absolute focus:top-4 focus:left-4 bg-bloomberg-blue text-terminal-black px-4 py-2 terminal-border z-50 font-terminal">
	Skip to content
</a>

<main id="main-content" class="min-h-screen w-full bg-terminal-black text-bloomberg-white font-terminal">
	<slot />
</main>

<!-- Global Help Modal -->
<HelpModal bind:isOpen={showHelp} shortcuts={globalShortcuts.getShortcuts()} />

<style>
	:global(.sr-only) {
		position: absolute;
		width: 1px;
		height: 1px;
		padding: 0;
		margin: -1px;
		overflow: hidden;
		clip: rect(0, 0, 0, 0);
		white-space: nowrap;
		border: 0;
	}

	:global(.focus\:not-sr-only:focus) {
		position: static;
		width: auto;
		height: auto;
		padding: 0.5rem 1rem;
		margin: 0;
		overflow: visible;
		clip: auto;
		white-space: normal;
	}

	/* Terminal focus indicators */
	:global(*:focus) {
		outline: 2px solid #FF6600;
		outline-offset: 2px;
		box-shadow: 0 0 5px #FF6600;
	}

	/* Bloomberg terminal color overrides */
	:global(.text-blue-400) {
		color: #0066CC;
	}

	:global(.text-green-400) {
		color: #00FF00;
	}

	:global(.text-red-400) {
		color: #FF0000;
	}

	/* Reduced motion support */
	@media (prefers-reduced-motion: reduce) {
		:global(.transition-colors),
		:global(.transition-all),
		:global(.animate-spin) {
			transition: none !important;
			animation: none !important;
		}
	}
</style>