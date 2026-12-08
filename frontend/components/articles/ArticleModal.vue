<template>
    <UModal fullscreen :title="article ? 'Редактирование статьи' : 'Создание статьи'" v-model:open="model">
        <template #body>
            <MdEditorWrapperClient 
                :article-types="articleTypes" 
                :close-modal="closeModal" 
                :submit="submit"
                :article="article"
            />
        </template>
    </UModal>
</template>

<script setup lang="ts">
import type { IArticleType, IArticle } from '~/models/entities/article.entities';
import MdEditorWrapperClient from '../mdEditor/MdEditorWrapper.client.vue';

const model = defineModel<boolean>();

interface IProps {
    articleTypes: IArticleType[] | undefined;
    submit: () => void;
    article?: IArticle;
}

const { articleTypes, submit, article } = defineProps<IProps>();

const closeModal = function() {
    model.value = false;
}
</script>

<style lang="scss" scoped></style>
