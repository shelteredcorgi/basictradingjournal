<script lang="ts">
	import { onMount } from 'svelte';
	import { invoke } from '@tauri-apps/api/tauri';

	interface UserStats {
		id: number;
		level: number;
		current_xp: number;
		total_xp: number;
		xp_to_next_level: number;
		current_streak: number;
		longest_streak: number;
		last_activity_date: string;
		trades_completed: number;
		winning_trades: number;
		losing_trades: number;
		created_at: string;
		updated_at: string;
	}

	interface Achievement {
		id: number;
		name: string;
		description: string;
		category: string;
		condition_type: string;
		condition_value: number;
		xp_reward: number;
		icon: string;
		rarity: string;
		is_active: boolean;
		created_at: string;
	}

	interface UserAchievement {
		id: number;
		user_id: number;
		achievement_id: number;
		earned_at: string;
		progress: number;
	}

	let userStats: UserStats | null = null;
	let achievements: [Achievement, UserAchievement][] = [];
	let loading = true;
	let showAchievements = false;
	let achievementsLoaded = false;
	let dbInitialized = false;

	onMount(async () => {
		// Ensure database is initialized first
		try {
			await invoke('init_database');
			dbInitialized = true;
			await loadXPData();
		} catch (error) {
			console.error('Failed to initialize database:', error);
			loading = false;
		}
	});

	async function loadXPData() {
		if (typeof window === 'undefined' || !dbInitialized) return;

		try {
			loading = true;
			userStats = await invoke<UserStats>('get_user_stats');
			// Only load achievements if they're being shown
			if (showAchievements && !achievementsLoaded) {
				await loadAchievements();
			}
		} catch (error) {
			console.error('Failed to load XP data:', error);
		} finally {
			loading = false;
		}
	}

	async function loadAchievements() {
		if (achievementsLoaded) return;

		try {
			achievements = await invoke<[Achievement, UserAchievement][]>('get_user_achievements');
			achievementsLoaded = true;
		} catch (error) {
			console.error('Failed to load achievements:', error);
		}
	}

	// Load achievements when they're first shown
	$: if (showAchievements && !achievementsLoaded) {
		loadAchievements();
	}

	function getXPProgress(): number {
		if (!userStats) return 0;
		const totalNeeded = userStats.xp_to_next_level;
		const current = userStats.current_xp;
		return (current / totalNeeded) * 100;
	}

	function getWinRate(): number {
		if (!userStats || userStats.trades_completed === 0) return 0;
		return (userStats.winning_trades / userStats.trades_completed) * 100;
	}

	function getRarityColor(rarity: string): string {
		switch (rarity) {
			case 'common': return 'text-terminal-muted';
			case 'rare': return 'text-primary';
			case 'epic': return 'text-warning';
			case 'legendary': return 'text-primary';
			default: return 'text-terminal-text';
		}
	}

	function formatNumber(num: number): string {
		if (num >= 1000000) {
			return (num / 1000000).toFixed(1) + 'M';
		} else if (num >= 1000) {
			return (num / 1000).toFixed(1) + 'K';
		}
		return num.toString();
	}
</script>

<div class="terminal-panel p-6 mb-6">
	<div class="flex justify-between items-center mb-4">
		<h2 class="text-xl font-terminal text-primary">TRADER STATS</h2>
		<button
			on:click={() => showAchievements = !showAchievements}
			class="text-primary hover:text-primary font-terminal text-sm transition-colors"
		>
			{showAchievements ? '[HIDE]' : '[ACHIEVEMENTS]'}
		</button>
	</div>

	{#if loading}
		<div class="text-center text-terminal-muted font-terminal">
			[LOADING...]
		</div>
	{:else if userStats}
		<!-- Main Stats Grid -->
		<div class="grid grid-cols-1 md:grid-cols-3 gap-4 mb-6">
			<!-- Level and XP -->
			<div class="terminal-panel p-4">
				<div class="text-center">
					<div class="text-3xl font-terminal text-warning mb-2">
						LVL {userStats.level}
					</div>
					<div class="text-sm text-terminal-muted font-terminal mb-2">
						{formatNumber(userStats.current_xp)} / {formatNumber(userStats.xp_to_next_level)} XP
					</div>
					<div class="w-full bg-terminal-dark border border-terminal-border h-4 mb-2">
						<div
							class="h-full bg-primary transition-all duration-300"
							style="width: {getXPProgress()}%"
						></div>
					</div>
					<div class="text-xs text-terminal-muted font-terminal">
						TOTAL: {formatNumber(userStats.total_xp)} XP
					</div>
				</div>
			</div>

			<!-- Trading Stats -->
			<div class="terminal-panel p-4">
				<div class="text-center">
					<div class="text-lg font-terminal text-terminal-text mb-2">
						TRADING RECORD
					</div>
					<div class="grid grid-cols-2 gap-2 text-sm font-terminal">
						<div class="text-success">
							W: {userStats.winning_trades}
						</div>
						<div class="text-danger">
							L: {userStats.losing_trades}
						</div>
						<div class="text-warning col-span-2">
							WIN RATE: {getWinRate().toFixed(1)}%
						</div>
						<div class="text-primary col-span-2">
							TOTAL: {userStats.trades_completed}
						</div>
					</div>
				</div>
			</div>

			<!-- Streak Stats -->
			<div class="terminal-panel p-4">
				<div class="text-center">
					<div class="text-lg font-terminal text-terminal-text mb-2">
						STREAK DATA
					</div>
					<div class="text-sm font-terminal space-y-1">
						<div class="text-warning">
							CURRENT: {userStats.current_streak}
						</div>
						<div class="text-primary">
							LONGEST: {userStats.longest_streak}
						</div>
						<div class="text-terminal-muted text-xs mt-2">
							{userStats.current_streak > 0 ? '[HOT]' : '[COLD]'}
						</div>
					</div>
				</div>
			</div>
		</div>

		<!-- Achievements Section -->
		{#if showAchievements}
			<div class="border-t border-terminal-border pt-4">
				<h3 class="text-lg font-terminal text-terminal-text mb-4">
					ACHIEVEMENTS UNLOCKED [{achievements.length}]
				</h3>

				{#if achievements.length === 0}
					<div class="text-center text-terminal-muted font-terminal py-8">
						[NO ACHIEVEMENTS YET]
						<div class="text-xs mt-2">Complete trades to unlock achievements</div>
					</div>
				{:else}
					<div class="grid grid-cols-1 md:grid-cols-2 lg:grid-cols-3 gap-3">
						{#each achievements as [achievement, userAchievement]}
							<div class="terminal-panel p-3 {getRarityColor(achievement.rarity)}">
								<div class="flex items-center justify-between mb-2">
									<span class="text-lg font-terminal">
										{achievement.icon}
									</span>
									<span class="text-xs font-terminal bg-terminal-dark px-2 py-1 terminal-border {getRarityColor(achievement.rarity)}">
										{achievement.rarity.toUpperCase()}
									</span>
								</div>
								<div class="text-sm font-terminal text-terminal-text font-bold mb-1">
									{achievement.name.toUpperCase()}
								</div>
								<div class="text-xs font-terminal text-terminal-muted mb-2">
									{achievement.description}
								</div>
								<div class="text-xs font-terminal text-warning">
									+{achievement.xp_reward} XP
								</div>
								<div class="text-xs font-terminal text-terminal-muted mt-1">
									{new Date(userAchievement.earned_at).toLocaleDateString()}
								</div>
							</div>
						{/each}
					</div>
				{/if}
			</div>
		{/if}
	{/if}
</div>

<style>
	/* Additional terminal styling for XP bars */
	.xp-bar {
		position: relative;
		overflow: hidden;
	}

	.xp-bar::after {
		content: '';
		position: absolute;
		top: 0;
		left: 0;
		right: 0;
		bottom: 0;
		background: repeating-linear-gradient(
			45deg,
			transparent,
			transparent 2px,
			rgba(255, 102, 0, 0.1) 2px,
			rgba(255, 102, 0, 0.1) 4px
		);
		pointer-events: none;
	}
</style>