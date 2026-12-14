import { ref, watchEffect } from 'vue';

export type ThemePreference = 'light' | 'dark' | 'system';

const STORAGE_KEY = 'colorful-playground-theme';

function loadPreference(): ThemePreference {
  if (typeof window === 'undefined') return 'system';
  const stored = window.localStorage.getItem(STORAGE_KEY);
  if (stored === 'light' || stored === 'dark' || stored === 'system') {
    return stored;
  }
  return 'system';
}

export function useTheme() {
  const preference = ref<ThemePreference>(loadPreference());
  const systemDark = ref<boolean>(
    typeof window !== 'undefined' && window.matchMedia('(prefers-color-scheme: dark)').matches,
  );

  if (typeof window !== 'undefined') {
    const media = window.matchMedia('(prefers-color-scheme: dark)');
    media.addEventListener('change', (event) => {
      systemDark.value = event.matches;
    });
  }

  watchEffect(() => {
    if (typeof document === 'undefined') return;
    const isDark =
      preference.value === 'dark' || (preference.value === 'system' && systemDark.value);
    document.documentElement.classList.toggle('dark', isDark);
    window.localStorage.setItem(STORAGE_KEY, preference.value);
  });

  function setPreference(next: ThemePreference) {
    preference.value = next;
  }

  return {
    preference,
    setPreference,
  };
}
