<script lang="ts">
	import { invoke } from '@tauri-apps/api/tauri';
	import { createEventDispatcher } from 'svelte';

	const dispatch = createEventDispatcher();

	export let isOpen = false;

	let preferences = {
		onboarding_completed: true,
		enable_xp_system: true,
		enable_hyperliquid: true,
		enable_nlp_quick_add: true,
		enable_prediction_markets: true,
		show_analytics_by_default: true
	};

	let loading = true;
	let saving = false;

	$: if (isOpen) {
		loadPreferences();
	}

	async function loadPreferences() {
		loading = true;
		try {
			const prefs = await invoke('get_user_preferences');
			preferences = prefs as typeof preferences;
		} catch (error) {
			console.error('Failed to load preferences:', error);
		} finally {
			loading = false;
		}
	}

	async function savePreferences() {
		saving = true;
		try {
			await invoke('save_user_preferences', { preferences });
			dispatch('preferencesUpdated', preferences);
			isOpen = false;
		} catch (error) {
			console.error('Failed to save preferences:', error);
			alert('Failed to save preferences: ' + error);
		} finally {
			saving = false;
		}
	}

	async function resetOnboarding() {
		if (confirm('This will show the onboarding wizard on next app launch. Continue?')) {
			preferences.onboarding_completed = false;
			await savePreferences();
		}
	}

	function close() {
		isOpen = false;
	}
</script>

{#if isOpen}
	<div class="fixed inset-0 bg-terminal-black bg-opacity-90 flex items-center justify-center z-50">
		<div class="bg-terminal-dark terminal-border max-w-2xl w-full mx-4 p-8">
			<!-- Header -->
			<div class="flex justify-between items-center mb-6">
				<div>
					<h2 class="text-2xl font-bold text-primary font-terminal">PREFERENCES</h2>
					<p class="text-terminal-muted text-sm font-terminal">Customize your trading journal experience</p>
				</div>
				<button
					on:click={close}
					class="text-terminal-muted hover:text-terminal-text transition-colors font-terminal text-2xl"
				>
					[X]
				</button>
			</div>

			{#if loading}
				<div class="flex items-center justify-center py-12">
					<div class="animate-spin rounded-full h-12 w-12 border-b-2 border-primary"></div>
				</div>
			{:else}
				<!-- Preferences Form -->
				<div class="space-y-4 mb-8">
					<!-- XP System -->
					<label class="flex items-center gap-4 bg-terminal-black terminal-border p-4 cursor-pointer hover:border-primary transition-colors">
						<input
							type="checkbox"
							bind:checked={preferences.enable_xp_system}
							class="w-5 h-5 accent-primary"
						/>
						<div class="flex-1">
							<h3 class="text-terminal-text font-terminal font-bold">XP & Leveling System</h3>
							<p class="text-terminal-muted text-sm font-terminal">Track streaks, earn achievements, and level up your trading skills.</p>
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
							<p class="text-terminal-muted text-sm font-terminal">Automatically sync trades from your Hyperliquid wallet.</p>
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

					<!-- Analytics Dashboard -->
					<label class="flex items-center gap-4 bg-terminal-black terminal-border p-4 cursor-pointer hover:border-primary transition-colors">
						<input
							type="checkbox"
							bind:checked={preferences.show_analytics_by_default}
							class="w-5 h-5 accent-primary"
						/>
						<div class="flex-1">
							<h3 class="text-terminal-text font-terminal font-bold">Show Analytics Dashboard</h3>
							<p class="text-terminal-muted text-sm font-terminal">Display analytics dashboard on launch (toggle with CMD+A).</p>
						</div>
					</label>
				</div>

				<!-- Actions -->
				<div class="flex justify-between items-center pt-4 border-t border-terminal-border">
					<button
						on:click={resetOnboarding}
						class="px-4 py-2 bg-terminal-black terminal-border text-warning hover:border-warning transition-colors font-terminal text-sm"
					>
						Reset Onboarding
					</button>

					<div class="flex gap-4">
						<button
							on:click={close}
							class="px-6 py-2 bg-terminal-black terminal-border text-terminal-text hover:border-terminal-text transition-colors font-terminal"
						>
							Cancel
						</button>

						<button
							on:click={savePreferences}
							disabled={saving}
							class="px-6 py-2 bg-primary text-terminal-black hover:bg-warning transition-colors font-terminal font-bold disabled:opacity-50"
						>
							{saving ? 'Saving...' : 'Save Preferences'}
						</button>
					</div>
				</div>
			{/if}
		</div>
	</div>
{/if}
