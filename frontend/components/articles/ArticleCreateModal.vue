<template>
    <UModal fullscreen title="Создание статьи" v-model:open="model">
        <template #body>
            <MdEditorWrapperClient :article-types="articleTypes" :close-modal="closeModal" :submit="submit"/>
        </template>
    </UModal>
</template>

<script setup lang="ts">
import type { IArticleType } from '~/models/entities/article.entities';
import MdEditorWrapperClient from '../mdEditor/MdEditorWrapper.client.vue';
const model = defineModel<boolean>()


interface IProps {
    articleTypes: IArticleType[] | undefined,
    submit: () => void,
}

const { articleTypes, submit } = defineProps<IProps>();

const closeModal = function() {
    model.value = false;
}
</script>

<style lang="scss" scoped></style>
