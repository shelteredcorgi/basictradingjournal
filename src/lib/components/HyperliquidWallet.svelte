<script lang="ts">
	import { invoke } from '@tauri-apps/api/tauri';
	import { onMount } from 'svelte';

	export let isOpen = false;

	let wallets: Array<{
		id: number;
		address: string;
		name: string | null;
		sync_enabled: boolean;
		sync_interval_minutes: number;
		last_sync_at: string | null;
	}> = [];

	let newWalletAddress = '';
	let newWalletName = '';
	let isAdding = false;
	let isLoading = false;
	let error: string | null = null;

	onMount(() => {
		if (isOpen) {
			loadWallets();
		}
	});

	$: if (isOpen) {
		loadWallets();
	}

	async function loadWallets() {
		isLoading = true;
		error = null;
		try {
			const result = await invoke<Array<[number, string, string | null, boolean, number, string | null]>>('get_hyperliquid_wallets');
			wallets = result.map(([id, address, name, sync_enabled, sync_interval_minutes, last_sync_at]) => ({
				id,
				address,
				name,
				sync_enabled,
				sync_interval_minutes,
				last_sync_at
			}));
		} catch (err) {
			error = `Failed to load wallets: ${err}`;
			console.error(error);
		} finally {
			isLoading = false;
		}
	}

	async function addWallet() {
		if (!newWalletAddress.trim()) {
			error = 'Wallet address is required';
			return;
		}

		// Validate Ethereum address format
		if (!newWalletAddress.match(/^0x[a-fA-F0-9]{40}$/)) {
			error = 'Invalid wallet address format (must be 0x followed by 40 hex characters)';
			return;
		}

		isAdding = true;
		error = null;

		try {
			await invoke('connect_hyperliquid_wallet', {
				address: newWalletAddress.trim(),
				name: newWalletName.trim() || null
			});

			newWalletAddress = '';
			newWalletName = '';
			await loadWallets();
		} catch (err) {
			error = `Failed to add wallet: ${err}`;
			console.error(error);
		} finally {
			isAdding = false;
		}
	}

	async function toggleSync(walletId: number, currentEnabled: boolean) {
		try {
			await invoke('update_hyperliquid_wallet', {
				walletId,
				name: null,
				syncEnabled: !currentEnabled,
				syncIntervalMinutes: null
			});
			await loadWallets();
		} catch (err) {
			error = `Failed to update wallet: ${err}`;
			console.error(error);
		}
	}

	async function updateSyncInterval(walletId: number, minutes: number) {
		try {
			await invoke('update_hyperliquid_wallet', {
				walletId,
				name: null,
				syncEnabled: null,
				syncIntervalMinutes: minutes
			});
			await loadWallets();
		} catch (err) {
			error = `Failed to update sync interval: ${err}`;
			console.error(error);
		}
	}

	async function syncWallet(walletId: number) {
		try {
			await invoke('sync_hyperliquid_wallet', { walletId });
			await loadWallets();
		} catch (err) {
			error = `Failed to sync wallet: ${err}`;
			console.error(error);
		}
	}

	async function deleteWallet(walletId: number) {
		if (!confirm('Are you sure you want to remove this wallet? This will not delete synced trades.')) {
			return;
		}

		try {
			await invoke('disconnect_hyperliquid_wallet', { walletId });
			await loadWallets();
		} catch (err) {
			error = `Failed to delete wallet: ${err}`;
			console.error(error);
		}
	}

	function formatDate(dateStr: string | null): string {
		if (!dateStr) return 'Never';
		try {
			const date = new Date(dateStr);
			return date.toLocaleString();
		} catch {
			return dateStr;
		}
	}

	function closeModal() {
		isOpen = false;
	}
</script>

{#if isOpen}
	<!-- Modal backdrop -->
	<div
		class="fixed inset-0 bg-terminal-black bg-opacity-80 flex items-center justify-center z-50"
		on:click={closeModal}
		role="button"
		tabindex="0"
	>
		<!-- Modal content -->
		<div
			class="terminal-panel p-6 w-full max-w-2xl mx-4 max-h-[90vh] overflow-y-auto"
			on:click|stopPropagation
			role="dialog"
		>
			<div class="flex justify-between items-center mb-6 border-b border-terminal-border pb-4">
				<h2 class="text-xl font-terminal text-bloomberg-white">HYPERLIQUID WALLET TRACKING</h2>
				<button
					on:click={closeModal}
					class="text-bloomberg-gray hover:text-bloomberg-orange text-2xl leading-none font-terminal"
				>
					[X]
				</button>
			</div>

			{#if error}
				<div class="mb-4 bg-red-900 bg-opacity-30 border border-red-500 rounded-lg p-3">
					<p class="text-sm text-red-300">{error}</p>
				</div>
			{/if}

			<!-- Add Wallet Form -->
			<div class="mb-6 terminal-border border p-4 rounded">
				<h3 class="text-lg font-terminal text-bloomberg-white mb-4">Add Wallet</h3>
				<div class="space-y-3">
					<div>
						<label class="block text-sm font-terminal text-bloomberg-gray mb-1">
							Wallet Address
						</label>
						<input
							type="text"
							bind:value={newWalletAddress}
							placeholder="0x..."
							class="w-full px-3 py-2 bg-gray-700 border border-gray-600 rounded text-white placeholder-gray-400 focus:outline-none focus:border-blue-500 font-mono text-sm"
						/>
					</div>
					<div>
						<label class="block text-sm font-terminal text-bloomberg-gray mb-1">
							Name (Optional)
						</label>
						<input
							type="text"
							bind:value={newWalletName}
							placeholder="My Trading Wallet"
							class="w-full px-3 py-2 bg-gray-700 border border-gray-600 rounded text-white placeholder-gray-400 focus:outline-none focus:border-blue-500"
						/>
					</div>
					<button
						on:click={addWallet}
						disabled={isAdding || !newWalletAddress.trim()}
						class="w-full px-4 py-2 bg-bloomberg-blue hover:bg-bloomberg-orange disabled:bg-gray-600 disabled:opacity-50 text-terminal-black terminal-border font-terminal transition-colors"
					>
						{isAdding ? 'Adding...' : 'Add Wallet'}
					</button>
				</div>
			</div>

			<!-- Wallets List -->
			<div>
				<h3 class="text-lg font-terminal text-bloomberg-white mb-4">Connected Wallets</h3>

				{#if isLoading}
					<div class="text-center py-8 text-bloomberg-gray">Loading...</div>
				{:else if wallets.length === 0}
					<div class="text-center py-8 text-bloomberg-gray terminal-border border rounded">
						No wallets connected. Add a wallet above to start tracking.
					</div>
				{:else}
					<div class="space-y-4">
						{#each wallets as wallet}
							<div class="terminal-border border p-4 rounded">
								<div class="flex justify-between items-start mb-3">
									<div class="flex-1">
										<div class="flex items-center gap-2 mb-1">
											<h4 class="font-terminal text-bloomberg-white">
												{wallet.name || 'Unnamed Wallet'}
											</h4>
											<span class="text-xs text-bloomberg-gray font-mono">
												{wallet.address.slice(0, 6)}...{wallet.address.slice(-4)}
											</span>
										</div>
										<p class="text-xs text-bloomberg-gray mb-2">
											Last sync: {formatDate(wallet.last_sync_at)}
										</p>
									</div>
									<button
										on:click={() => deleteWallet(wallet.id)}
										class="text-red-400 hover:text-red-300 text-sm"
									>
										Remove
									</button>
								</div>

								<div class="flex items-center gap-4">
									<label class="flex items-center gap-2">
										<input
											type="checkbox"
											checked={wallet.sync_enabled}
											on:change={() => toggleSync(wallet.id, wallet.sync_enabled)}
											class="w-4 h-4 text-blue-600 bg-gray-700 border-gray-600 rounded"
										/>
										<span class="text-sm text-gray-300">Auto-sync</span>
									</label>

									<select
										value={wallet.sync_interval_minutes}
										on:change={(e) => updateSyncInterval(wallet.id, parseInt(e.target.value))}
										disabled={!wallet.sync_enabled}
										class="text-sm bg-gray-700 border border-gray-600 rounded px-2 py-1 text-white disabled:opacity-50"
									>
										<option value="1">Every minute</option>
										<option value="5">Every 5 minutes</option>
										<option value="15">Every 15 minutes</option>
										<option value="60">Every hour</option>
									</select>

									<button
										on:click={() => syncWallet(wallet.id)}
										class="px-3 py-1 bg-bloomberg-blue hover:bg-bloomberg-orange text-terminal-black terminal-border font-terminal text-sm transition-colors"
									>
										Sync Now
									</button>
								</div>
							</div>
						{/each}
					</div>
				{/if}
			</div>
		</div>
	</div>
{/if}

