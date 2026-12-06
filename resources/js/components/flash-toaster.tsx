import { usePage } from '@inertiajs/react';
import { MoonIcon, SunIcon } from 'lucide-react';
import { useTheme } from 'next-themes';
import { useEffect, useRef } from 'react';
import { toast } from 'sonner';

import { Button } from '@/components/ui/button';

export function FlashToaster() {
    const page = usePage();
    const lastToast = useRef<string | null>(null);
    const toastMessage = page.flash?.toast;

    useEffect(() => {
        if (typeof toastMessage === 'string' && toastMessage.length > 0 && toastMessage !== lastToast.current) {
            lastToast.current = toastMessage;
            toast.success(toastMessage);
        }
    }, [toastMessage]);

    return null;
}

export function ThemeToggle() {
    const { resolvedTheme, setTheme } = useTheme();
    const isDark = resolvedTheme === 'dark';

    return (
        <Button
            type="button"
            variant="ghost"
            size="icon"
            onClick={() => setTheme(isDark ? 'light' : 'dark')}
            aria-label="Toggle color theme"
        >
            <SunIcon className="size-4 scale-100 rotate-0 transition-all dark:scale-0 dark:-rotate-90" />
            <MoonIcon className="absolute size-4 scale-0 rotate-90 transition-all dark:scale-100 dark:rotate-0" />
        </Button>
    );
}
