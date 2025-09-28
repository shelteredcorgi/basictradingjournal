<script lang="ts">
	import { invoke } from '@tauri-apps/api/tauri';
	import { onMount } from 'svelte';

	export let isOpen = false;

	interface MistakeCategory {
		id: number;
		name: string;
		description: string | null;
		severity: string;
		color: string | null;
		created_at: string;
	}

	let categories: MistakeCategory[] = [];
	let loading = false;
	let showCreateForm = false;
	let editingCategory: MistakeCategory | null = null;

	// Form data
	let formData = {
		name: '',
		description: '',
		severity: 'medium',
		color: '#F59E0B'
	};

	const severityOptions = [
		{ value: 'low', label: 'Low', color: '#10B981', icon: '🟢' },
		{ value: 'medium', label: 'Medium', color: '#F59E0B', icon: '🟡' },
		{ value: 'high', label: 'High', color: '#EF4444', icon: '🔴' },
		{ value: 'critical', label: 'Critical', color: '#7C2D12', icon: '💀' }
	];

	const colorOptions = [
		'#EF4444', '#F59E0B', '#10B981', '#3B82F6', '#8B5CF6',
		'#EC4899', '#06B6D4', '#84CC16', '#F97316', '#6B7280'
	];

	onMount(() => {
		if (isOpen) {
			loadCategories();
		}
	});

	async function loadCategories() {
		loading = true;
		try {
			categories = await invoke<MistakeCategory[]>('get_mistake_categories');
		} catch (error) {
			console.error('Failed to load mistake categories:', error);
		} finally {
			loading = false;
		}
	}

	function resetForm() {
		formData = {
			name: '',
			description: '',
			severity: 'medium',
			color: '#F59E0B'
		};
		editingCategory = null;
		showCreateForm = false;
	}

	function startEdit(category: MistakeCategory) {
		editingCategory = category;
		formData = {
			name: category.name,
			description: category.description || '',
			severity: category.severity,
			color: category.color || '#F59E0B'
		};
		showCreateForm = true;
	}

	async function saveCategory() {
		try {
			if (editingCategory) {
				// Note: We'll need to add update_mistake_category command later
				console.log('Update category:', formData);
				alert('Update functionality coming soon');
			} else {
				await invoke('create_mistake_category', {
					name: formData.name,
					description: formData.description || null,
					severity: formData.severity
				});
			}

			resetForm();
			loadCategories();
		} catch (error) {
			console.error('Failed to save category:', error);
			alert('Failed to save category: ' + error);
		}
	}

	function getSeverityInfo(severity: string) {
		return severityOptions.find(opt => opt.value === severity) || severityOptions[1];
	}

	function close() {
		isOpen = false;
		resetForm();
	}

	$: if (isOpen) {
		loadCategories();
	}
</script>

{#if isOpen}
	<!-- Modal Backdrop -->
	<div
		class="fixed inset-0 bg-black bg-opacity-50 z-50 flex items-center justify-center p-4"
		role="dialog"
		aria-modal="true"
		aria-labelledby="mistake-modal-title"
	>
		<!-- Modal Content -->
		<div class="bg-gray-800 rounded-lg shadow-xl max-w-4xl w-full max-h-[90vh] overflow-hidden">
			<!-- Header -->
			<div class="flex items-center justify-between p-6 border-b border-gray-700">
				<h2 id="mistake-modal-title" class="text-xl font-semibold text-white">
					Mistake Taxonomy
				</h2>
				<button
					on:click={close}
					class="text-gray-400 hover:text-white transition-colors"
					aria-label="Close"
				>
					<svg class="w-6 h-6" fill="none" stroke="currentColor" viewBox="0 0 24 24">
						<path stroke-linecap="round" stroke-linejoin="round" stroke-width="2" d="M6 18L18 6M6 6l12 12" />
					</svg>
				</button>
			</div>

			<!-- Content -->
			<div class="p-6 overflow-y-auto max-h-[70vh]">
				{#if loading}
					<div class="flex items-center justify-center py-8">
						<div class="animate-spin rounded-full h-8 w-8 border-b-2 border-blue-400"></div>
					</div>
				{:else}
					<!-- Create New Button -->
					<div class="flex justify-between items-center mb-6">
						<h3 class="text-lg font-medium text-white">
							{categories.length} {categories.length === 1 ? 'Category' : 'Categories'}
						</h3>
						<button
							on:click={() => showCreateForm = true}
							class="bg-red-600 hover:bg-red-700 px-4 py-2 rounded font-medium transition-colors flex items-center gap-2"
						>
							<span>+</span>
							New Category
						</button>
					</div>

					<!-- Create/Edit Form -->
					{#if showCreateForm}
						<div class="bg-gray-700 p-6 rounded-lg mb-6">
							<h4 class="text-lg font-medium text-white mb-4">
								{editingCategory ? 'Edit Category' : 'Create New Mistake Category'}
							</h4>

							<div class="grid grid-cols-1 md:grid-cols-2 gap-4">
								<!-- Name -->
								<div>
									<label for="name" class="block text-sm font-medium text-gray-300 mb-2">
										Category Name *
									</label>
									<input
										id="name"
										type="text"
										bind:value={formData.name}
										class="w-full px-3 py-2 border border-gray-600 rounded-md bg-gray-800 text-white focus:outline-none focus:ring-2 focus:ring-red-500"
										placeholder="e.g., FOMO Entry, Revenge Trading"
										required
									/>
								</div>

								<!-- Severity -->
								<div>
									<label for="severity" class="block text-sm font-medium text-gray-300 mb-2">
										Severity Level *
									</label>
									<select
										id="severity"
										bind:value={formData.severity}
										class="w-full px-3 py-2 border border-gray-600 rounded-md bg-gray-800 text-white focus:outline-none focus:ring-2 focus:ring-red-500"
									>
										{#each severityOptions as option}
											<option value={option.value}>
												{option.icon} {option.label}
											</option>
										{/each}
									</select>
								</div>
							</div>

							<!-- Description -->
							<div class="mt-4">
								<label for="description" class="block text-sm font-medium text-gray-300 mb-2">
									Description
								</label>
								<textarea
									id="description"
									bind:value={formData.description}
									rows="3"
									class="w-full px-3 py-2 border border-gray-600 rounded-md bg-gray-800 text-white focus:outline-none focus:ring-2 focus:ring-red-500"
									placeholder="Describe this type of mistake and when it typically occurs..."
								></textarea>
							</div>

							<!-- Color Selection -->
							<div class="mt-4">
								<label class="block text-sm font-medium text-gray-300 mb-2">
									Category Color
								</label>
								<div class="flex gap-2 flex-wrap">
									{#each colorOptions as color}
										<button
											type="button"
											on:click={() => formData.color = color}
											class="w-8 h-8 rounded-full border-2 {formData.color === color ? 'border-white' : 'border-gray-600'} transition-all hover:scale-110"
											style="background-color: {color}"
											aria-label="Select color {color}"
										></button>
									{/each}
								</div>
							</div>

							<!-- Form Actions -->
							<div class="flex gap-3 mt-6">
								<button
									on:click={saveCategory}
									disabled={!formData.name.trim()}
									class="bg-red-600 hover:bg-red-700 disabled:bg-gray-600 px-4 py-2 rounded font-medium transition-colors"
								>
									{editingCategory ? 'Update' : 'Create'} Category
								</button>
								<button
									on:click={resetForm}
									class="bg-gray-600 hover:bg-gray-700 px-4 py-2 rounded font-medium transition-colors"
								>
									Cancel
								</button>
							</div>
						</div>
					{/if}

					<!-- Categories List -->
					{#if categories.length === 0}
						<div class="text-center py-12">
							<div class="text-gray-400 mb-4">
								<svg class="w-16 h-16 mx-auto mb-4" fill="none" stroke="currentColor" viewBox="0 0 24 24">
									<path stroke-linecap="round" stroke-linejoin="round" stroke-width="1" d="M12 9v2m0 4h.01m-6.938 4h13.856c1.54 0 2.502-1.667 1.732-2.5L13.732 4c-.77-.833-1.964-.833-2.732 0L4.082 16.5c-.77.833.192 2.5 1.732 2.5z" />
								</svg>
							</div>
							<h3 class="text-lg font-medium text-gray-300 mb-2">No mistake categories yet</h3>
							<p class="text-gray-400 mb-4">Create categories to help track and learn from trading mistakes</p>
							<button
								on:click={() => showCreateForm = true}
								class="bg-red-600 hover:bg-red-700 px-4 py-2 rounded font-medium transition-colors"
							>
								Create Category
							</button>
						</div>
					{:else}
						<div class="grid gap-4">
							{#each categories as category}
								{@const severityInfo = getSeverityInfo(category.severity)}
								<div class="bg-gray-700 p-4 rounded-lg border-l-4" style="border-left-color: {category.color || severityInfo.color}">
									<div class="flex items-start justify-between">
										<div class="flex-1">
											<div class="flex items-center gap-3 mb-2">
												<div
													class="w-3 h-3 rounded-full"
													style="background-color: {category.color || severityInfo.color}"
												></div>
												<h4 class="text-lg font-medium text-white">{category.name}</h4>
												<span class="px-2 py-1 rounded text-xs text-white" style="background-color: {severityInfo.color}">
													{severityInfo.icon} {severityInfo.label}
												</span>
											</div>

											{#if category.description}
												<p class="text-gray-300 mb-3">{category.description}</p>
											{/if}

											<div class="text-sm text-gray-400">
												Created: {new Date(category.created_at).toLocaleDateString()}
											</div>
										</div>

										<div class="flex gap-2 ml-4">
											<button
												on:click={() => startEdit(category)}
												class="text-yellow-400 hover:text-yellow-300 transition-colors"
												aria-label="Edit category"
											>
												<svg class="w-5 h-5" fill="none" stroke="currentColor" viewBox="0 0 24 24">
													<path stroke-linecap="round" stroke-linejoin="round" stroke-width="2" d="M11 5H6a2 2 0 00-2 2v11a2 2 0 002 2h11a2 2 0 002-2v-5m-1.414-9.414a2 2 0 112.828 2.828L11.828 15H9v-2.828l8.586-8.586z" />
												</svg>
											</button>
										</div>
									</div>
								</div>
							{/each}
						</div>
					{/if}

					<!-- Default Categories Info -->
					<div class="mt-8 p-4 bg-blue-900 bg-opacity-30 rounded-lg">
						<h4 class="text-sm font-medium text-blue-400 mb-2">💡 Suggested Categories</h4>
						<div class="text-sm text-gray-300 grid grid-cols-1 md:grid-cols-2 gap-2">
							<div>• FOMO Entry (Medium)</div>
							<div>• Revenge Trading (High)</div>
							<div>• Position Sizing Error (High)</div>
							<div>• Ignoring Stop Loss (Critical)</div>
							<div>• Overconfidence (Medium)</div>
							<div>• Poor Timing (Low)</div>
							<div>• Emotional Exit (Medium)</div>
							<div>• Incomplete Research (Medium)</div>
						</div>
					</div>
				{/if}
			</div>
		</div>
	</div>
{/if}