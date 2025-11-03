<script lang="ts">
	import { invoke } from '@tauri-apps/api/tauri';
	import { createEventDispatcher } from 'svelte';

	const dispatch = createEventDispatcher();

	let currentStep = 0;
	let preferences = {
		onboarding_completed: false,
		enable_xp_system: true,
		enable_hyperliquid: true,
		enable_nlp_quick_add: true,
		enable_prediction_markets: true,
		show_analytics_by_default: true
	};

	const steps = [
		{
			title: 'Welcome to Trading Journal',
			description: 'A local-first application for tracking your trades, analyzing performance, and building better trading habits.',
			content: `
				<div class="space-y-4 text-terminal-muted font-terminal">
					<p>All your data stays on your machine. No cloud, no account required.</p>
					<p>Let's customize your experience in the next few steps.</p>
				</div>
			`
		},
		{
			title: 'Choose Your Features',
			description: 'Enable only the features you need. You can change these later in settings.',
			content: 'features'
		},
		{
			title: 'Quick Start Guide',
			description: 'Learn the basics to get started quickly.',
			content: `
				<div class="space-y-4 text-terminal-muted font-terminal text-sm">
					<div class="bg-terminal-dark terminal-border p-4">
						<h3 class="text-primary font-bold mb-2">Adding Trades</h3>
						<p>Press <kbd class="bg-terminal-black px-2 py-1 text-warning">CMD+N</kbd> to open quick add.</p>
						<p class="mt-2 text-xs">Try: "bought 100 AAPL at 150" or "long BTC at 45000"</p>
					</div>

					<div class="bg-terminal-dark terminal-border p-4">
						<h3 class="text-primary font-bold mb-2">View Analytics</h3>
						<p>Press <kbd class="bg-terminal-black px-2 py-1 text-warning">CMD+A</kbd> to toggle analytics dashboard.</p>
						<p class="mt-2 text-xs">Track win rate, P&L, and performance metrics.</p>
					</div>

					<div class="bg-terminal-dark terminal-border p-4">
						<h3 class="text-primary font-bold mb-2">Your Data</h3>
						<p>Database: <code class="text-warning">~/TradingJournal/journal.db</code></p>
						<p class="mt-2 text-xs">All data stored locally. Export anytime from Settings.</p>
					</div>
				</div>
			`
		}
	];

	async function nextStep() {
		if (currentStep < steps.length - 1) {
			currentStep++;
		} else {
			await completeOnboarding();
		}
	}

	function previousStep() {
		if (currentStep > 0) {
			currentStep--;
		}
	}

	async function completeOnboarding() {
		preferences.onboarding_completed = true;

		try {
			await invoke('save_user_preferences', { preferences });
			dispatch('complete', preferences);
		} catch (error) {
			console.error('Failed to save preferences:', error);
		}
	}

	async function skipOnboarding() {
		// Set all to defaults and skip
		preferences.onboarding_completed = true;
		try {
			await invoke('save_user_preferences', { preferences });
			dispatch('complete', preferences);
		} catch (error) {
			console.error('Failed to save preferences:', error);
		}
	}
</script>

<div class="fixed inset-0 bg-terminal-black bg-opacity-95 flex items-center justify-center z-50">
	<div class="bg-terminal-dark terminal-border max-w-2xl w-full mx-4 p-8">
		<!-- Header -->
		<div class="mb-8 text-center">
			<h1 class="text-3xl font-bold text-primary font-terminal mb-2">
				{steps[currentStep].title}
			</h1>
			<p class="text-terminal-muted font-terminal text-sm">
				{steps[currentStep].description}
			</p>
		</div>

		<!-- Progress Indicator -->
		<div class="flex justify-center gap-2 mb-8">
			{#each steps as _, index}
				<div
					class="h-1 w-12 transition-colors {index === currentStep ? 'bg-primary' : index < currentStep ? 'bg-success' : 'bg-terminal-border'}"
				></div>
			{/each}
		</div>

		<!-- Content -->
		<div class="mb-8 min-h-[300px]">
			{#if steps[currentStep].content === 'features'}
				<div class="space-y-4">
					<!-- XP System -->
					<label class="flex items-center gap-4 bg-terminal-black terminal-border p-4 cursor-pointer hover:border-primary transition-colors">
						<input
							type="checkbox"
							bind:checked={preferences.enable_xp_system}
							class="w-5 h-5 accent-primary"
						/>
						<div class="flex-1">
							<h3 class="text-terminal-text font-terminal font-bold">XP & Leveling System</h3>
							<p class="text-terminal-muted text-sm font-terminal">Gamified tracking to build consistent trading habits with streaks and achievements.</p>
						</div>
					</label>

					<!-- Hyperliquid -->
					<label class="flex items-center gap-4 bg-terminal-black terminal-border p-4 cursor-pointer hover:border-primary transition-colors">
						<input
							type="checkbox"
							bind:checked={preferences.enable_hyperliquid}
							class="w-5 h-5 accent-primary"
						/>
						<div class="flex-1">
							<h3 class="text-terminal-text font-terminal font-bold">Hyperliquid Integration</h3>
							<p class="text-terminal-muted text-sm font-terminal">Auto-sync trades from your Hyperliquid wallet.</p>
						</div>
					</label>

					<!-- NLP Quick Add -->
					<label class="flex items-center gap-4 bg-terminal-black terminal-border p-4 cursor-pointer hover:border-primary transition-colors">
						<input
							type="checkbox"
							bind:checked={preferences.enable_nlp_quick_add}
							class="w-5 h-5 accent-primary"
						/>
						<div class="flex-1">
							<h3 class="text-terminal-text font-terminal font-bold">Natural Language Processing</h3>
							<p class="text-terminal-muted text-sm font-terminal">Use plain English to quickly log trades ("bought 100 AAPL at 150").</p>
						</div>
					</label>

					<!-- Prediction Markets -->
					<label class="flex items-center gap-4 bg-terminal-black terminal-border p-4 cursor-pointer hover:border-primary transition-colors">
						<input
							type="checkbox"
							bind:checked={preferences.enable_prediction_markets}
							class="w-5 h-5 accent-primary"
						/>
						<div class="flex-1">
							<h3 class="text-terminal-text font-terminal font-bold">Prediction Markets Support</h3>
							<p class="text-terminal-muted text-sm font-terminal">Track trades on Polymarket, Kalshi, and other prediction platforms.</p>
						</div>
					</label>

					<!-- Analytics -->
					<label class="flex items-center gap-4 bg-terminal-black terminal-border p-4 cursor-pointer hover:border-primary transition-colors">
						<input
							type="checkbox"
							bind:checked={preferences.show_analytics_by_default}
							class="w-5 h-5 accent-primary"
						/>
						<div class="flex-1">
							<h3 class="text-terminal-text font-terminal font-bold">Show Analytics Dashboard</h3>
							<p class="text-terminal-muted text-sm font-terminal">Display analytics dashboard on launch (can toggle with CMD+A).</p>
						</div>
					</label>
				</div>
			{:else}
				{@html steps[currentStep].content}
			{/if}
		</div>

		<!-- Navigation -->
		<div class="flex justify-between items-center">
			<button
				on:click={skipOnboarding}
				class="text-terminal-muted hover:text-terminal-text transition-colors font-terminal text-sm"
			>
				Skip Setup
			</button>

			<div class="flex gap-4">
				{#if currentStep > 0}
					<button
						on:click={previousStep}
						class="px-6 py-2 bg-terminal-black terminal-border text-terminal-text hover:border-primary transition-colors font-terminal"
					>
						Back
					</button>
				{/if}

				<button
					on:click={nextStep}
					class="px-6 py-2 bg-primary text-terminal-black hover:bg-warning transition-colors font-terminal font-bold"
				>
					{currentStep === steps.length - 1 ? 'Get Started' : 'Next'}
				</button>
			</div>
		</div>
	</div>
</div>

<style>
	kbd {
		border: 1px solid var(--terminal-border, #404040);
	}
</style>
