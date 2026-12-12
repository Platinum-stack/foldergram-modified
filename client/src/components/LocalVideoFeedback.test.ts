import { enableAutoUnmount, mount } from '@vue/test-utils';
import { afterEach, describe, expect, it } from 'vitest';

import LocalVideoFeedback from './LocalVideoFeedback.vue';

enableAutoUnmount(afterEach);

const pending = { pending: true, hasFrame: false, failed: false };

function mountFeedback() {
  return mount(LocalVideoFeedback, {
    props: { poster: '/thumbnails/reel.webp', state: pending },
    attachTo: document.body
  });
}

describe('LocalVideoFeedback', () => {
  it('keeps the cover visible until the first frame arrives without rendering a spinner', async () => {
    const wrapper = mountFeedback();
    expect(wrapper.get('img').isVisible()).toBe(true);
    expect(wrapper.find('[role="status"]').exists()).toBe(false);

    await wrapper.setProps({ state: { ...pending, pending: false, hasFrame: true } });
    expect(wrapper.get('img').isVisible()).toBe(false);
  });

  it('shows a failure and Retry without a loading spinner', async () => {
    const wrapper = mountFeedback();
    await wrapper.setProps({ state: { ...pending, pending: false, failed: true } });
    expect(wrapper.get('[role="alert"]').isVisible()).toBe(true);
    expect(wrapper.find('[role="status"]').exists()).toBe(false);

    await wrapper.get('button').trigger('click');
    expect(wrapper.emitted('retry')).toHaveLength(1);
  });
});
