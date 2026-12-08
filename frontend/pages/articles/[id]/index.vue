<template>
  <div class="page-container">
    <ArticlePage :article-id="id"/>
  </div>
</template>

<script setup lang="ts">
import ArticlePage from '~/components/articles/ArticlePage.vue';

const route = useRoute()
const id = route.params.id

useHead({
  title: 'Agora RU — Статьи',
})
</script>

