<template>
  <ArticleModal
    :article-types="article_types_response?.data"
    v-model="isOpenArticleCreateModal"
    :submit="onArticleCreated"
  />

  <div class="articles-container">
    <!-- Кнопка создания -->
    <div class="article-create">
      <ClientOnly>
        <UButton
          icon="material-symbols:add-circle-outline-rounded"
          size="lg"
          color="primary"
          variant="soft"
          @click="openModal"
        >
          Создать статью
        </UButton>
      </ClientOnly>
    </div>

    <!-- Панель фильтров и сортировки -->
    <ArticlesFiltersBar
      v-model:search="search"
      v-model:sort-by="sort_by"
      v-model:sort-order="sort_order"
      v-model:article-type="extra.article_type"
      v-model:is-confirmed="extra.is_confirmed"
      :article-types="article_types_response?.data"
      @reset="resetFilters"
    />

    <!-- Скелетон на время загрузки -->
    <div class="articles-container__content" v-if="pending">
      <ArticleListItemSkeleton v-for="i in skeletonCount" :key="i" />
    </div>

    <!-- Список статей -->
    <div class="articles-container__content" v-else-if="response?.data?.length">
      <ArticleListItem
        v-for="article in response.data"
        :key="article.id"
        :data="article"
      />
    </div>

    <!-- Пустое состояние -->
    <UCard v-else-if="!pending" class="articles-container__empty-card">
      <div class="articles-container__empty">
        <UIcon name="material-symbols:article-outline-rounded" class="articles-container__empty-icon" />
        <p class="articles-container__empty-text">Статьи не найдены</p>
        <UButton
          v-if="hasActiveFilters"
          variant="ghost"
          size="sm"
          @click="resetFilters"
        >
          Сбросить фильтры
        </UButton>
      </div>
    </UCard>

    <!-- Пагинация -->
    <div class="articles-container__pagination">
      <UPagination
        v-if="paginationValue"
        v-model:page="page"
        :items-per-page="limit"
        :total="paginationValue.total"
      />
    </div>
  </div>
</template>

<script setup lang="ts">
import type { IArticlesResponse, IArticleTypesResponse } from '~/models/api/article.api';
import type { IPaginationValue } from '~/models/api/meta.api';
import ArticleListItem from './ArticleListItem.vue';
import ArticleListItemSkeleton from './ArticleListItemSkeleton.vue';
import ArticleModal from './ArticleModal.vue';
import ArticlesFiltersBar from './ArticlesFiltersBar.vue';

const {
  page,
  limit,
  search,
  sort_by,
  sort_order,
  extra,
  params,
  resetFilters,
} = useListFilters(
  {
    article_type:    undefined as number | undefined,
    is_confirmed: undefined as boolean | undefined,
  },
  {
    defaultSortBy: 'created_at',
    defaultSortOrder: 'desc',
    syncUrl: true,
    extraFromUrl: (q) => ({
      article_type:    q.article_type    ? Number(q.article_type) : undefined,
      is_confirmed: q.is_confirmed === 'true'  ? true
                  : q.is_confirmed === 'false' ? false
                  : undefined,
    }),
    extraToUrl: (extra) => {
      const out: Record<string, string> = {};
      if (extra.article_type    !== undefined) out.article_type    = String(extra.article_type);
      if (extra.is_confirmed !== undefined) out.is_confirmed = String(extra.is_confirmed);
      return out;
    },
  }
);


const { data: response, refresh, pending } = await useApi<IArticlesResponse>('/api/articles', {
  query: params,
});

const { data: article_types_response } = await useApi<IArticleTypesResponse>('/api/article_types');

// ---- Пагинация ----
const paginationValue = computed<IPaginationValue | null>(() => {
  if (!response.value?.meta) return null;
  return {
    page: page.value,
    total: response.value.meta.total_count,
    items: limit,
  };
});

// Количество скелетонов = сколько было элементов до, иначе 5
const skeletonCount = computed(() => response.value?.data?.length || 5);


// ---- Признак активных фильтров (для пустого состояния) ----
const hasActiveFilters = computed(() =>
  !!search.value ||
  sort_by.value !== 'created_at' ||
  sort_order.value !== 'desc' ||
  extra.article_type !== undefined ||
  extra.is_confirmed !== undefined
);

const isOpenArticleCreateModal = ref(false);
const openModal = ():void => {
  isOpenArticleCreateModal.value = true
};

function onArticleCreated() {
  page.value = 1;
  refresh();
}
</script>

<style lang="scss" scoped>
.articles-container {
  flex: 1;
  display: flex;
  flex-direction: column;
  justify-content: space-between;
  row-gap: 1rem;

  .article-create {
    width: 100%;
    min-height: 42px;
    height: auto;
    display: flex;
    align-items: center;
    justify-content: flex-end;
    margin-top: 0.5rem;
  }

  &__content {
    flex: 1;
    display: flex;
    flex-direction: column;
    row-gap: 1rem;
  }

  &__empty-card {
    flex: 1;
  }

  &__empty {
    display: flex;
    flex-direction: column;
    align-items: center;
    justify-content: center;
    gap: 0.75rem;
    padding: 2rem 0;
    color: var(--ui-text-muted);
  }

  &__empty-icon {
    font-size: 3rem;
    opacity: 0.4;
  }

  &__empty-text {
    font-size: $text-sm;
    margin: 0;
  }

  &__pagination {
    width: 100%;
    display: flex;
    justify-content: center;
    align-items: center;
  }
}
</style>
