import { stripCodeFence } from '../../src/shared/lib/inline-edit-fence.ts'

const INPUTS = ['````', '`````', '``````', '```', '```ts', '```ts\n', '  ```ts  ', '```\n```', '```ts\nconst a = 1\n```', '```ts```', '``` ```']

console.log(JSON.stringify(INPUTS.map((input) => [input, stripCodeFence(input)])))
