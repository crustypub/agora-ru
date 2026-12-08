<template>
  <ListingFormModal v-model="isFormOpen" :listing="editing ?? undefined" :submit="onSaved" />

  <div class="marketplace">
    <div class="marketplace__create">
      <ClientOnly>
        <UButton
          icon="material-symbols:add-circle-outline-rounded"
          size="lg"
          color="primary"
          variant="soft"
          @click="openCreate"
        >
          Разместить объявление
        </UButton>
      </ClientOnly>
    </div>

    <div v-if="response?.data?.length" class="marketplace__list">
      <UCard v-for="listing in response.data" :key="listing.id">
        <template #header>
          <div class="marketplace__head">
            <h2 class="marketplace__title">{{ listing.title }}</h2>
            <span class="marketplace__price">{{ formatPrice(listing.price) }}</span>
          </div>
        </template>

        <div class="marketplace__images">
          <img v-for="src in listing.images" :key="src" :src="src" :alt="listing.title" loading="lazy" />
        </div>
        <p class="marketplace__description">{{ listing.description }}</p>

        <template #footer>
          <div class="marketplace__footer">
            <NuxtLink :to="`/users/${listing.created_by.id}`" class="marketplace__author">
              <UAvatar :src="listing.created_by.avatar_url || ''" :alt="authorName(listing)" size="xs" />
              <span>{{ authorName(listing) }}</span>
            </NuxtLink>

            <div class="marketplace__meta">
              <span class="marketplace__date">
                {{ formatDate(listing.created_at) }}
                <template v-if="isEdited(listing)">· изменено</template>
              </span>
              <template v-if="authUser?.id === listing.created_by.id">
                <UButton icon="material-symbols:edit-outline-rounded" size="xs" color="neutral" variant="ghost" @click="openEdit(listing)" />
                <UButton icon="material-symbols:delete-outline-rounded" size="xs" color="error" variant="ghost" @click="onDelete(listing.id)" />
              </template>
            </div>
          </div>
        </template>
      </UCard>
    </div>

    <UCard v-else-if="!pending">
      <p class="marketplace__empty">Объявлений пока нет</p>
    </UCard>

    <div class="marketplace__pagination">
      <UPagination v-if="total > limit" v-model:page="page" :items-per-page="limit" :total="total" />
    </div>
  </div>
</template>

<script setup lang="ts">
import type { IListingsResponse } from '~/models/api/listing.api';
import type { IListing } from '~/models/entities/listing.entities';
import ListingFormModal from './ListingFormModal.vue';

const page = ref(1);
const limit = 12;
const isFormOpen = ref(false);
const editing = ref<IListing | null>(null);
const authUser = useAuthUser();

const { data: response, refresh, pending } = await useApi<IListingsResponse>('/api/listings', {
  query: { page, limit },
});

const total = computed(() => response.value?.meta?.total_count ?? 0);

const authorName = (listing: IListing) => {
  const { first_name, username } = listing.created_by;
  return first_name || username || 'Без имени';
};

const formatPrice = (price: number) =>
  new Intl.NumberFormat('ru-RU', { style: 'currency', currency: 'EUR', maximumFractionDigits: 0 }).format(price);

const formatDate = (timestamp: number) =>
  new Date(timestamp * 1000).toLocaleDateString('ru-RU', { day: 'numeric', month: 'long', year: 'numeric' });

// shortcut: an edit made within the same second as creation is not marked; upgrade with an explicit is_edited flag
const isEdited = (listing: IListing) => listing.updated_at !== listing.created_at;

const openCreate = () => {
  editing.value = null;
  isFormOpen.value = true;
};

const openEdit = (listing: IListing) => {
  editing.value = listing;
  isFormOpen.value = true;
};

const onSaved = () => {
  page.value = 1;
  refresh();
};

const onDelete = async (id: string) => {
  try {
    await useApiCall(`/api/listings/${id}`, { method: 'DELETE' });
    useNotify().success('Объявление удалено');
    refresh();
  } catch (e) {
    console.error('Failed to delete listing:', e);
    useNotify().error('Не удалось удалить объявление');
  }
};
</script>

<style lang="scss" scoped>
.marketplace {
  display: flex;
  flex-direction: column;
  row-gap: 1rem;

  &__create {
    display: flex;
    justify-content: flex-end;
    margin-top: 0.5rem;
  }

  &__list {
    display: grid;
    grid-template-columns: repeat(auto-fill, minmax(280px, 1fr));
    gap: 1rem;
  }

  &__head {
    display: flex;
    justify-content: space-between;
    align-items: baseline;
    gap: 0.75rem;
  }

  &__title {
    font-size: $text-md;
    font-weight: 600;
    color: var(--ui-text-highlighted);
    margin: 0;
  }

  &__price {
    font-size: $text-md;
    font-weight: 600;
    color: var(--ui-text-highlighted);
    white-space: nowrap;
  }

  &__images {
    display: flex;
    flex-wrap: wrap;
    gap: 0.5rem;
    margin-bottom: 0.75rem;

    img {
      height: 160px;
      width: auto;
      max-width: 100%;
      object-fit: contain;
    }
  }

  &__description {
    font-size: $text-sm;
    color: var(--ui-text-muted);
    white-space: pre-line;
    display: -webkit-box;
    -webkit-line-clamp: 4;
    -webkit-box-orient: vertical;
    overflow: hidden;
  }

  &__footer {
    display: flex;
    justify-content: space-between;
    align-items: center;
    gap: 0.5rem;
    flex-wrap: wrap;
  }

  &__author {
    display: flex;
    align-items: center;
    gap: 0.5rem;
    font-size: $text-sm;
    color: var(--ui-text-highlighted);

    &:hover {
      color: var(--ui-primary);
    }
  }

  &__meta {
    display: flex;
    align-items: center;
    gap: 0.125rem;
  }

  &__date {
    font-size: $text-xs;
    color: var(--ui-text-muted);
    margin-right: 0.25rem;
  }

  &__empty {
    text-align: center;
    color: var(--ui-text-muted);
    margin: 0;
  }

  &__pagination {
    display: flex;
    justify-content: center;
  }
}
</style>
