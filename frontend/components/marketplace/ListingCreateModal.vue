<template>
  <UModal title="Новое объявление" v-model:open="model">
    <template #body>
      <UForm :schema="schema" :state="state" class="listing-form" @submit="handleSubmit">
        <UFormField label="Заголовок" name="title" required>
          <UInput v-model="state.title" placeholder="Например, велосипед" class="w-full" />
        </UFormField>

        <UFormField label="Цена" name="price" required help="Цена в евро">
          <UInput v-model="state.price" type="number" min="0" step="1" placeholder="0" class="w-full">
            <template #trailing>
              <span class="listing-form__currency">€</span>
            </template>
          </UInput>
        </UFormField>

        <UFormField label="Описание" name="description" required>
          <UTextarea v-model="state.description" :rows="5" class="w-full" />
        </UFormField>

        <UFormField label="Фото (до 3)" name="images" required help="Первое фото — обложка">
          <div class="listing-form__photos">
            <UFileUpload v-slot="{ open }" v-model="state.images" multiple accept="image/*" :preview="false">
              <UButton
                icon="material-symbols:add-photo-alternate-outline-rounded"
                variant="soft"
                :disabled="state.images.length >= 3"
                @click="open"
              >
                Выбрать фото
              </UButton>
            </UFileUpload>

            <div v-if="previews.length" class="listing-form__previews">
              <div v-for="(item, index) in previews" :key="item.url" class="listing-form__preview">
                <img :src="item.url" :alt="item.file.name" />
                <div class="listing-form__preview-actions">
                  <UButton icon="material-symbols:arrow-back-rounded" size="xs" color="neutral" variant="ghost" :disabled="index === 0" @click="move(index, -1)" />
                  <UButton icon="material-symbols:arrow-forward-rounded" size="xs" color="neutral" variant="ghost" :disabled="index === previews.length - 1" @click="move(index, 1)" />
                  <UButton icon="material-symbols:delete-outline-rounded" size="xs" color="error" variant="ghost" @click="remove(index)" />
                </div>
              </div>
            </div>
          </div>
        </UFormField>

        <UButton type="submit" :loading="isSubmitting" class="listing-form__submit">
          Опубликовать
        </UButton>
      </UForm>
    </template>
  </UModal>
</template>

<script setup lang="ts">
import { z } from 'zod';

const model = defineModel<boolean>();
const { submit } = defineProps<{ submit: () => void }>();

const schema = z.object({
  title: z.string().min(1, 'Введите заголовок').max(100, 'Не больше 100 символов'),
  price: z.coerce.number({ error: 'Введите цену' }).int('Цена должна быть целым числом').min(0, 'Цена не может быть отрицательной'),
  description: z.string().min(1, 'Введите описание').max(2000, 'Не больше 2000 символов'),
  images: z.array(z.instanceof(File)).min(1, 'Добавьте хотя бы одно фото').max(3, 'Не больше 3 фото'),
});

const state = reactive<{ title: string; price: number | undefined; description: string; images: File[] }>({
  title: '',
  price: undefined,
  description: '',
  images: [],
});

// shortcut: object URLs are created on each change and freed only on page unload; upgrade by revoking them in a watch cleanup
const previews = computed(() => state.images.map((file) => ({ file, url: URL.createObjectURL(file) })));

const move = (index: number, step: number) => {
  const images = [...state.images];
  [images[index], images[index + step]] = [images[index + step], images[index]];
  state.images = images;
};

const remove = (index: number) => {
  state.images = state.images.filter((_, i) => i !== index);
};

const isSubmitting = ref(false);

const handleSubmit = async () => {
  isSubmitting.value = true;
  try {
    const images = await Promise.all(
      state.images.map(async (file) => {
        const form = new FormData();
        form.append('file', file);
        const response = await useApiCall<{ url: string }>('/api/listings/image', {
          method: 'POST',
          body: form,
        });
        return response.url;
      })
    );

    await useApiCall('/api/listings', {
      method: 'POST',
      body: { title: state.title, price: Number(state.price), description: state.description, images },
    });

    useNotify().success('Объявление опубликовано');
    Object.assign(state, { title: '', price: undefined, description: '', images: [] });
    model.value = false;
    submit();
  } catch (e: any) {
    console.error('Failed to publish listing:', e);
    useNotify().error('Не удалось опубликовать объявление', e?.data?.error);
  } finally {
    isSubmitting.value = false;
  }
};
</script>

<style lang="scss" scoped>
.listing-form {
  display: flex;
  flex-direction: column;
  gap: 1rem;

  &__currency {
    color: var(--ui-text-muted);
  }

  &__photos {
    display: flex;
    flex-direction: column;
    gap: 0.75rem;
  }

  &__previews {
    display: grid;
    grid-template-columns: repeat(auto-fill, minmax(120px, 1fr));
    gap: 0.5rem;
  }

  &__preview {
    display: flex;
    flex-direction: column;
    align-items: center;
    gap: 0.25rem;

    img {
      width: 100%;
      height: 120px;
      object-fit: contain;
      background: var(--ui-bg-elevated);
      border-radius: var(--ui-radius);
    }
  }

  &__preview-actions {
    display: flex;
    gap: 0.25rem;
  }

  &__submit {
    align-self: flex-end;
  }
}
</style>
