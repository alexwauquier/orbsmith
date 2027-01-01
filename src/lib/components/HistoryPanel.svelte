<script lang="ts">
  import * as Item from "$lib/components/ui/item";
  import { Button } from "$lib/components/ui/button";
  import AppIcon from "$lib/components/AppIcon.svelte";
  import Trash2Icon from "@lucide/svelte/icons/trash-2";
  import type { AppSummary, HistoryEntry } from "$lib/api";
  import { describeEnd, formatRunTime, formatSpan, summarizeHistory } from "$lib/history";
  import { formatAgo } from "$lib/time";

  let {
    entries,
    now,
    appsById,
    onclear
  }: {
    /** Newest first. */
    entries: HistoryEntry[];
    now: number;
    appsById: Map<string, AppSummary>;
    onclear: () => void;
  } = $props();
</script>

<div class="flex flex-col gap-3">
  {#if entries.length === 0}
    <p class="text-sm text-muted-foreground">
      No past runs yet. Games show up here once they stop, with how long they ran.
    </p>
  {:else}
    <div class="flex items-center gap-2">
      <p class="text-xs text-muted-foreground tabular-nums">{summarizeHistory(entries)}</p>
      <Button
        variant="ghost"
        size="icon-sm"
        class="ml-auto"
        aria-label="Clear the history"
        title="Clear the history"
        onclick={onclear}
      >
        <Trash2Icon />
      </Button>
    </div>
    <div class="flex flex-col gap-2">
      <!-- Unkeyed: a hand-edited file may hold duplicates. -->
      {#each entries as entry}
        <Item.Root variant="outline" size="sm" title={formatSpan(entry)}>
          <Item.Media variant="image">
            <AppIcon
              app={{
                id: entry.appId,
                name: entry.appName,
                iconHash: appsById.get(entry.appId)?.iconHash ?? null
              }}
              class="size-full"
            />
          </Item.Media>
          <Item.Content class="min-w-0">
            <Item.Title class="w-full truncate">{entry.appName}</Item.Title>
            <Item.Description class="text-xs tabular-nums">
              {describeEnd(entry.reason)} · {formatRunTime(entry.ranSecs)} ·
              {formatAgo(entry.endedAt, now)}
            </Item.Description>
          </Item.Content>
        </Item.Root>
      {/each}
    </div>
  {/if}
</div>
