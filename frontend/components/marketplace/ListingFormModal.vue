<template>
  <UModal :title="listing ? 'Редактирование объявления' : 'Новое объявление'" v-model:open="model">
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
              <div v-for="(src, index) in previews" :key="index" class="listing-form__preview">
                <img :src="src" :alt="`Фото ${index + 1}`" />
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
          {{ listing ? 'Сохранить' : 'Опубликовать' }}
        </UButton>
      </UForm>
    </template>
  </UModal>
</template>

<script setup lang="ts">
import { z } from 'zod';
import type { IListing } from '~/models/entities/listing.entities';

const model = defineModel<boolean>();
const { submit, listing } = defineProps<{ submit: () => void; listing?: IListing }>();

const schema = z.object({
  title: z.string().min(1, 'Введите заголовок').max(100, 'Не больше 100 символов'),
  price: z.coerce.number({ error: 'Введите цену' }).int('Цена должна быть целым числом').min(0, 'Цена не может быть отрицательной'),
  description: z.string().min(1, 'Введите описание').max(2000, 'Не больше 2000 символов'),
  images: z.array(z.union([z.instanceof(File), z.string()])).min(1, 'Добавьте хотя бы одно фото').max(3, 'Не больше 3 фото'),
});

const state = reactive<{ title: string; price: number | undefined; description: string; images: (File | string)[] }>({
  title: '',
  price: undefined,
  description: '',
  images: [],
});

watch(model, (open) => {
  if (!open) return;
  Object.assign(state, {
    title: listing?.title ?? '',
    price: listing?.price,
    description: listing?.description ?? '',
    images: listing?.images ?? [],
  });
});

// shortcut: object URLs are created on each change and freed only on page unload; upgrade by revoking them in a watch cleanup
const previews = computed(() => state.images.map((item) => (typeof item === 'string' ? item : URL.createObjectURL(item))));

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
      state.images.map(async (item) => {
        if (typeof item === 'string') return item;
        const form = new FormData();
        form.append('file', item);
        const response = await useApiCall<{ url: string }>('/api/listings/image', {
          method: 'POST',
          body: form,
        });
        return response.url;
      })
    );

    const body = { title: state.title, price: Number(state.price), description: state.description, images };

    if (listing) {
      await useApiCall(`/api/listings/${listing.id}`, { method: 'PATCH', body });
      useNotify().success('Объявление обновлено');
    } else {
      await useApiCall('/api/listings', { method: 'POST', body });
      useNotify().success('Объявление опубликовано');
    }

    model.value = false;
    submit();
  } catch (e: any) {
    console.error('Failed to save listing:', e);
    useNotify().error('Не удалось сохранить объявление', e?.data?.error);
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
