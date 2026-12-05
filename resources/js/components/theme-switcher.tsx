import { MoonIcon, SunIcon } from 'lucide-react';
import { useTheme } from '../themes/theme-provider';
import { Button } from './ui/button';

export function ThemeSwitcher() {
    const { resolvedTheme, setTheme } = useTheme();
    const dark = resolvedTheme === 'dark';
    const next = dark ? 'light' : 'dark';
    const label = `Switch to ${next} theme`;
    const Icon = dark ? SunIcon : MoonIcon;

    return (
        <Button variant="outline" size="icon" aria-label={label} title={label} onClick={() => setTheme(next)}>
            <Icon size={18} aria-hidden="true" />
        </Button>
    );
}
