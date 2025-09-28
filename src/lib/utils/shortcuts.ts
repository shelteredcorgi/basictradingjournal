export interface ShortcutHandler {
	key: string;
	ctrl?: boolean;
	meta?: boolean;
	shift?: boolean;
	alt?: boolean;
	description: string;
	handler: () => void;
}

export class ShortcutManager {
	private shortcuts: ShortcutHandler[] = [];
	private isListening = false;

	constructor() {
		this.handleKeyDown = this.handleKeyDown.bind(this);
	}

	register(shortcut: ShortcutHandler) {
		this.shortcuts.push(shortcut);
	}

	unregister(key: string) {
		this.shortcuts = this.shortcuts.filter(s => s.key !== key);
	}

	startListening() {
		if (!this.isListening) {
			document.addEventListener('keydown', this.handleKeyDown);
			this.isListening = true;
		}
	}

	stopListening() {
		if (this.isListening) {
			document.removeEventListener('keydown', this.handleKeyDown);
			this.isListening = false;
		}
	}

	private handleKeyDown(event: KeyboardEvent) {
		// Skip if user is typing in an input field
		const target = event.target as HTMLElement;
		if (
			target.tagName === 'INPUT' ||
			target.tagName === 'TEXTAREA' ||
			target.contentEditable === 'true'
		) {
			return;
		}

		for (const shortcut of this.shortcuts) {
			if (this.matchesShortcut(event, shortcut)) {
				event.preventDefault();
				shortcut.handler();
				break;
			}
		}
	}

	private matchesShortcut(event: KeyboardEvent, shortcut: ShortcutHandler): boolean {
		return (
			event.key.toLowerCase() === shortcut.key.toLowerCase() &&
			!!event.ctrlKey === !!shortcut.ctrl &&
			!!event.metaKey === !!shortcut.meta &&
			!!event.shiftKey === !!shortcut.shift &&
			!!event.altKey === !!shortcut.alt
		);
	}

	getShortcuts(): ShortcutHandler[] {
		return [...this.shortcuts];
	}
}

// Global shortcut manager instance
export const globalShortcuts = new ShortcutManager();

// Helper function to format shortcut display
export function formatShortcut(shortcut: ShortcutHandler): string {
	const parts: string[] = [];

	if (shortcut.ctrl) parts.push('Ctrl');
	if (shortcut.meta) parts.push('Cmd');
	if (shortcut.shift) parts.push('Shift');
	if (shortcut.alt) parts.push('Alt');

	parts.push(shortcut.key.toUpperCase());

	return parts.join(' + ');
}

// Common shortcuts
export const commonShortcuts = {
	quickAdd: {
		key: 'n',
		meta: true,
		description: 'Quick Add Trade'
	},
	search: {
		key: 'k',
		meta: true,
		description: 'Search/Filter'
	},
	analytics: {
		key: 'a',
		meta: true,
		description: 'Go to Analytics'
	},
	settings: {
		key: ',',
		meta: true,
		description: 'Go to Settings'
	},
	help: {
		key: '?',
		shift: true,
		description: 'Show Help'
	},
	escape: {
		key: 'Escape',
		description: 'Close Modal/Cancel'
	}
};