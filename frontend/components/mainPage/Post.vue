<template>
    <UCard class="post-card" :ui="{ body: 'p-3 sm:p-4' }">
        <div class="post-inner">
            <UAvatar :src="data?.author?.avatar_url || ''" :alt="data?.author?.first_name || '.'" size="md" />
            <div class="post-content">
                <div class="post-header">
                    <span class="post-content__title">
                        {{ data.title }}
                    </span>
                    <div class="post-header__time">
                        <ClientOnly>
                            <span class="post-footer__created_at">{{ postFormatDateTime(data.created_at) }}</span>
                        </ClientOnly>
                    </div>
                </div>
                <div class="post-footer">
                    <div class="post-footer__user">
                        <span class="post-footer__name" v-if="data?.author?.first_name">{{ data.author.first_name }}</span>
                        <NuxtLink to="/" class="post-footer__username" v-if="data?.author?.username">@{{
                            data.author.username }}
                        </NuxtLink>
                    </div>
                    <div class="post-footer__action-btns">
                        <UButton icon="material-symbols:mode-comment-outline-rounded" size="xs" color="neutral"
                            variant="ghost">{{ Number(postData?.comments_count) || 0 }}</UButton>
                        <UButton icon="material-symbols:favorite" size="xs" color="red" :variant="postData?.is_liked ? 'subtle' : 'ghost'"
                            @click="() => updatePostLike(postData.id)">{{
                                Number(postData?.likes_count) || 0 }}</UButton>
                    </div>
                </div>
            </div>
        </div>
    </UCard>
</template>
<script setup lang="ts">
import { useApiCall } from '~/composables/useApi';
import { postFormatDateTime } from '~/helpers/common';
import type { IPostResponseItem } from '~/models/entities/post.entities';

interface IProps {
    data: IPostResponseItem
}

const { data } = defineProps<IProps>();

const postData = ref<IPostResponseItem>(data);

const updatePostLike = async function (postId: string) {
    const postDataSnapshot: IPostResponseItem = { ...postData.value };
    const isLiked = postData.value.is_liked;

    try {
        postData.value = {
            ...postData.value,
            is_liked: !isLiked,
            likes_count: postData.value.likes_count + (isLiked ? -1 : 1),
        }

        await useApiCall('/api/post_rating', {
            method: 'POST',
            body: {
                post_id: postId,
                operation_type: isLiked ? 'Remove' : 'Add',
            },
        })
    } catch (e) {
        postData.value = postDataSnapshot
        console.error(e);
    }
}

</script>

<style lang="scss" scoped>
.post-inner {
    display: flex;
    align-items: center;
    column-gap: .5rem;
    font-size: 11px;
}

.post-content {
    width: 100%;
    height: 100%;
    display: flex;
    flex-direction: column;
    min-width: 0;

    &__title {
        color: var(--ui-text-highlighted);
        font-size: $text-base;
        font-weight: 600;
        white-space: nowrap;
        overflow: hidden;
        text-overflow: ellipsis;
        display: block;
    }
}

.post-header {
    width: 100%;
    height: max-content;
    display: flex;
    justify-content: space-between;
    align-items: flex-start;
    overflow: hidden;
    row-gap: 4px;
    column-gap: 8px;

    &__time {
        width: max-content;
        display: flex;
        justify-content: flex-end;
        flex-shrink: 0;
    }
}

.post-footer {
    width: 100%;
    justify-content: space-between;
    display: flex;
    align-items: center;

    &__user {
        display: flex;
        align-items: center;
        column-gap: 4px;
    }

    &__name {
        font-size: 1em;
    }

    &__username {
        color: var(--ui-primary);
    }

    &__created_at {
        font-size: $text-xs;
        color: var(--ui-text-muted);
        white-space: nowrap;
    }

    &__action-btns {
        display: flex;
        column-gap: 8px;
    }
}
</style>