import { Link } from '@inertiajs/react';
import { CirclePlusIcon, GlobeIcon } from 'lucide-react';
import * as React from 'react';

import { Button } from '@/components/ui/button';
import {
    SidebarGroup,
    SidebarGroupContent,
    SidebarMenu,
    SidebarMenuButton,
    SidebarMenuItem,
} from '@/components/ui/sidebar';

export function NavMain({
    items,
    currentPath,
    canCreateBooking,
}: {
    items: {
        title: string;
        url: string;
        icon?: React.ReactNode;
    }[];
    currentPath: string;
    canCreateBooking: boolean;
}) {
    return (
        <SidebarGroup>
            <SidebarGroupContent className="flex flex-col gap-2">
                <SidebarMenu>
                    <SidebarMenuItem className="flex items-center gap-2">
                        {canCreateBooking ? (
                            <SidebarMenuButton
                                asChild
                                tooltip="New Reservation"
                                className="min-w-8 bg-primary text-primary-foreground duration-200 ease-linear hover:bg-primary/90 hover:text-primary-foreground active:bg-primary/90 active:text-primary-foreground"
                            >
                                <Link href="/admin/reservations?new=1">
                                    <CirclePlusIcon />
                                    <span>New Reservation</span>
                                </Link>
                            </SidebarMenuButton>
                        ) : (
                            <SidebarMenuButton
                                asChild
                                tooltip="Housekeeping Queue"
                                className="min-w-8 bg-primary text-primary-foreground duration-200 ease-linear hover:bg-primary/90 hover:text-primary-foreground active:bg-primary/90 active:text-primary-foreground"
                            >
                                <Link href="/admin/housekeeping">
                                    <CirclePlusIcon />
                                    <span>Housekeeping Queue</span>
                                </Link>
                            </SidebarMenuButton>
                        )}
                        <Button
                            size="icon"
                            className="size-8 group-data-[collapsible=icon]:opacity-0"
                            variant="outline"
                            asChild
                        >
                            <Link href="/" title="Guest Booking Portal">
                                <GlobeIcon />
                                <span className="sr-only">Guest Portal</span>
                            </Link>
                        </Button>
                    </SidebarMenuItem>
                </SidebarMenu>
                <SidebarMenu>
                    {items.map((item) => {
                        const isActive =
                            currentPath === item.url ||
                            (item.url !== '/admin/dashboard' && currentPath.startsWith(item.url));
                        return (
                            <SidebarMenuItem key={item.title}>
                                <SidebarMenuButton asChild tooltip={item.title} isActive={isActive}>
                                    <Link href={item.url} prefetch>
                                        {item.icon}
                                        <span>{item.title}</span>
                                    </Link>
                                </SidebarMenuButton>
                            </SidebarMenuItem>
                        );
                    })}
                </SidebarMenu>
            </SidebarGroupContent>
        </SidebarGroup>
    );
}
