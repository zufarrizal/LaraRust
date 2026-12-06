import * as React from 'react';
import { Area, AreaChart, CartesianGrid, XAxis } from 'recharts';

import { Card, CardAction, CardContent, CardDescription, CardHeader, CardTitle } from '@/components/ui/card';
import { ChartContainer, ChartTooltip, ChartTooltipContent, type ChartConfig } from '@/components/ui/chart';
import { ToggleGroup, ToggleGroupItem } from '@/components/ui/toggle-group';
import type { AuditTrendPoint } from '@/types/hotel';

const chartConfig = {
    room_revenue: {
        label: 'Room Revenue ($)',
        color: 'var(--primary)',
    },
    extra_revenue: {
        label: 'Extras & F&B ($)',
        color: 'var(--chart-2)',
    },
} satisfies ChartConfig;

export function ChartAreaInteractive({ trend }: { trend: AuditTrendPoint[] }) {
    const [metricMode, setMetricMode] = React.useState<'revenue' | 'occupancy'>('revenue');

    return (
        <Card className="@container/card">
            <CardHeader>
                <CardTitle>
                    {metricMode === 'revenue' ? 'Daily Night Audit Revenue' : 'Daily Occupancy Trend (%)'}
                </CardTitle>
                <CardDescription>
                    Verified nightly snapshots from closed night audits ({trend.length} days)
                </CardDescription>
                <CardAction>
                    <ToggleGroup
                        type="single"
                        value={metricMode}
                        onValueChange={(value) => {
                            if (value === 'revenue' || value === 'occupancy') setMetricMode(value);
                        }}
                        variant="outline"
                        className="*:data-[slot=toggle-group-item]:px-3!"
                    >
                        <ToggleGroupItem value="revenue">Revenue ($)</ToggleGroupItem>
                        <ToggleGroupItem value="occupancy">Occupancy (%)</ToggleGroupItem>
                    </ToggleGroup>
                </CardAction>
            </CardHeader>
            <CardContent className="px-2 pt-4 sm:px-6 sm:pt-6">
                {trend.length === 0 ? (
                    <div className="flex h-[240px] items-center justify-center text-sm text-muted-foreground">
                        No night audit snapshots recorded yet.
                    </div>
                ) : (
                    <ChartContainer config={chartConfig} className="aspect-auto h-[250px] w-full">
                        <AreaChart data={trend}>
                            <defs>
                                <linearGradient id="fillRoomRev" x1="0" y1="0" x2="0" y2="1">
                                    <stop offset="5%" stopColor="var(--primary)" stopOpacity={0.8} />
                                    <stop offset="95%" stopColor="var(--primary)" stopOpacity={0.1} />
                                </linearGradient>
                                <linearGradient id="fillExtraRev" x1="0" y1="0" x2="0" y2="1">
                                    <stop offset="5%" stopColor="var(--chart-2)" stopOpacity={0.6} />
                                    <stop offset="95%" stopColor="var(--chart-2)" stopOpacity={0.05} />
                                </linearGradient>
                            </defs>
                            <CartesianGrid vertical={false} />
                            <XAxis
                                dataKey="date"
                                tickLine={false}
                                axisLine={false}
                                tickMargin={8}
                                tickFormatter={(value) =>
                                    new Date(value).toLocaleDateString('en-US', {
                                        month: 'short',
                                        day: 'numeric',
                                    })
                                }
                            />
                            <ChartTooltip
                                cursor={false}
                                content={
                                    <ChartTooltipContent
                                        labelFormatter={(value) =>
                                            new Date(value).toLocaleDateString('en-US', {
                                                month: 'short',
                                                day: 'numeric',
                                                year: 'numeric',
                                            })
                                        }
                                        indicator="dot"
                                    />
                                }
                            />
                            {metricMode === 'revenue' ? (
                                <>
                                    <Area
                                        dataKey="extra_revenue"
                                        type="natural"
                                        fill="url(#fillExtraRev)"
                                        stroke="var(--chart-2)"
                                        stackId="a"
                                    />
                                    <Area
                                        dataKey="room_revenue"
                                        type="natural"
                                        fill="url(#fillRoomRev)"
                                        stroke="var(--primary)"
                                        stackId="a"
                                    />
                                </>
                            ) : (
                                <Area
                                    dataKey="occupancy_rate"
                                    name="Occupancy %"
                                    type="natural"
                                    fill="url(#fillRoomRev)"
                                    stroke="var(--primary)"
                                />
                            )}
                        </AreaChart>
                    </ChartContainer>
                )}
            </CardContent>
        </Card>
    );
}
