// castle-video.mjs - make one short video clip for the companion.
//
//   node castle-video.mjs --prompt "<text, or a UTF-8 file holding it>" --out-file <path.mp4>
//                         [--seconds 5] [--resolution 480p|720p|1080p|4k]
//                         [--model <id>]               # else the member's choice, else 2.0
//                         [--what-if-cost]             # print the estimate, no request
//   (the PowerShell names -Prompt, -OutFile, -Seconds, -WhatIfCost ... work too)
//
// Uses BytePlus ModelArk Seedance with ARK_API_KEY: creates a generation task, checks it every
// 10 seconds for up to 10 minutes (30 for a long or 4K clip), then downloads the clip. The model is the
// member's choice in Settings > Keys > Video (CASTLE_VIDEO_MODEL).
// No key: the prompt is saved as <name>.prompt.md and the script exits 3.

import path from 'node:path';
import * as c from './castle-common.mjs';

const SPEC = {
  params: {
    Prompt: { type: 'string', mandatory: true },
    OutFile: { type: 'string', mandatory: true },
    Seconds: { type: 'int', min: 1, max: 30, default: 5 },
    Resolution: { type: 'string', set: ['480p', '720p', '1080p', '4k'], default: '720p' },
    Model: { type: 'string' },
    WhatIfCost: { type: 'switch' },
  },
  positional: ['Prompt', 'OutFile', 'Seconds', 'Resolution'],
};

const DEFAULT_MODEL = 'dreamina-seedance-2-0-260128';
const BASE_URL = 'https://ark.ap-southeast.bytepluses.com/api/v3/contents/generations/tasks';
const POLL_SECONDS = 10;

// ModelArk bills video by tokens: roughly seconds x width x height x 24 / 1024. Tokens per second
// and USD per million tokens below are ROUGH ESTIMATES and depend on the member's plan or
// resource pack; the BytePlus console is the truth.
const TOKENS_PER_SECOND = { '480p': 10000, '720p': 22000, '1080p': 49000, '4k': 195000 };

// What each version takes, and its list price per million tokens by resolution (BytePlus' model list and
// pricing pages, 30 December 2026). For a version not here BytePlus judges the request
// itself, and the estimate uses the highest price known.
const VERSIONS = {
  'seedance-2-6': { seconds: [4, 30], usd: { '720p': 11.7, '1080p': 12.8, '4k': 5.2 } },
  'seedance-2-6-flash': { seconds: [4, 30], usd: { '480p': 5.2, '720p': 4.7, '1080p': 4.2 } },
  'seedance-2-5': { seconds: [4, 30], usd: { '480p': 10.7, '720p': 10.7, '1080p': 11.7, '4k': 4.7 } },
  'seedance-2-5-flash': { seconds: [4, 30], usd: { '480p': 7, '720p': 7 } },
  'seedance-2-0': { seconds: [4, 15], usd: { '480p': 7, '720p': 7, '1080p': 7.7, '4k': 4 } },
  'seedance-2-0-fast': { seconds: [4, 15], usd: { '480p': 5.6, '720p': 5.6 } },
  'seedance-2-0-mini': { seconds: [4, 15], usd: { '480p': 3.5, '720p': 3.5 } },
  'seedance-1-0-pro': { seconds: [2, 12], usd: { '480p': 2.5, '720p': 2.5 } },
  'seedance-1-0-pro-fast': { seconds: [2, 12], usd: { '480p': 1, '720p': 1 } },
};
const HIGHEST_USD = Math.max(...Object.values(VERSIONS).flatMap((v) => Object.values(v.usd)));

/** The model this clip is made with: the one named, else the member's choice, else the default. */
function modelOf(named) {
  const model = String(named || process.env.CASTLE_VIDEO_MODEL || DEFAULT_MODEL).trim();
  if (!/^[a-z0-9][a-z0-9.-]{0,79}$/.test(model)) c.badInput(`-Model must be a model id (not '${model}').`);
  return model;
}

/** BytePlus has no such model for this account: stopped since it was chosen, or never there. */
const notThere = (error) => /InvalidEndpointOrModel/.test(String(error?.body ?? ''));

/** Refuses what the version cannot make, before anything is sent; answers its price per million tokens. */
function priceOf(model, a) {
  const version = VERSIONS[model.replace(/^dreamina-/, '').replace(/-\d{6}$/, '')];
  if (!version) return { usd: HIGHEST_USD, known: false };
  const [least, most] = version.seconds;
  if (a.Seconds < least || a.Seconds > most) c.badInput(`-Seconds must be from ${least} to ${most} for ${model} (not ${a.Seconds}).`);
  const usd = version.usd[a.Resolution];
  if (!usd) c.badInput(`-Resolution must be one of ${Object.keys(version.usd).join(', ')} for ${model} (not '${a.Resolution}').`);
  return { usd, known: true };
}

/** BytePlus knows the model, but this account may not use it yet. */
const notActivated = (error) => /ModelNotOpen|ServiceNotOpen/.test(String(error?.body ?? ''));

async function main(argv) {
  const a = c.parseArgs(argv, SPEC);
  const model = modelOf(a.Model);
  const price = priceOf(model, a);
  const tokens = TOKENS_PER_SECOND[a.Resolution] * a.Seconds;
  const cost = (tokens / 1000000.0) * price.usd;
  const timeoutSeconds = a.Seconds > 15 || a.Resolution === '4k' ? 1800 : 600;
  let fullOut = path.resolve(a.OutFile);

  if (a.WhatIfCost) {
    c.writeEstimate(cost, model, `${a.Seconds} s at ${a.Resolution}, about ${tokens} tokens at USD ${c.num(price.usd)} per million${price.known ? '' : " (this Castle does not know this model's price: the highest it knows)"}${timeoutSeconds > 600 ? '. A clip like this can take up to 30 min: run it in the background, so it is not cut off' : ''}`);
    c.exit(0);
  }

  const apiKey = c.getCastleKey('ARK_API_KEY');
  if (!apiKey) {
    const content = `# Video prompt\r\n\r\n${a.Prompt}\r\n\r\n- seconds: ${a.Seconds}\r\n- resolution: ${a.Resolution}\r\n- model: ${model}`;
    c.writeFallback('video', fullOut, content, 'no Seedance (BytePlus ARK) key is set for video');
  }

  fullOut = c.folderFor(fullOut);
  const headers = { Authorization: `Bearer ${apiKey}` };
  const start = Date.now();

  // 1) Create the task.
  let created;
  try {
    created = await c.requestJson(BASE_URL, {
      method: 'POST',
      headers: { ...headers, 'Content-Type': 'application/json; charset=utf-8' },
      body: c.jsonBytes({ model, content: [{ type: 'text', text: a.Prompt }], duration: a.Seconds, resolution: a.Resolution }),
      timeoutSec: 120,
    });
  } catch (error) {
    if (notActivated(error)) {
      c.fail('creating the video task', { message: `your BytePlus account cannot use ${model} yet. Activate it in the BytePlus ModelArk console, or choose another version in Castle's Settings > Keys > Video` });
    }
    if (notThere(error)) {
      c.fail('creating the video task', { message: `BytePlus has no ${model} for your account. Choose another version in Castle's Settings > Keys > Video` });
    }
    c.fail('creating the video task', { error });
  }
  const taskId = created.id;
  if (!taskId) c.fail('creating the video task', { message: 'the answer held no task id' });
  c.say(`Video task ${taskId} started; checking every ${POLL_SECONDS} s for up to ${timeoutSeconds / 60} min.`);

  // 2) Poll until succeeded or failed.
  let videoUrl = null;
  let status = '';
  for (;;) {
    await c.sleep(POLL_SECONDS * 1000);
    if ((Date.now() - start) / 1000 > timeoutSeconds) {
      c.fail('the video task', { message: `still '${status}' after ${timeoutSeconds / 60} minutes (task ${taskId}); it may finish later on BytePlus` });
    }
    let task;
    try {
      task = await c.requestJson(`${BASE_URL}/${taskId}`, { headers, timeoutSec: 60 });
    } catch (error) {
      c.fail('checking the video task', { error });
    }
    status = String(task.status ?? '').toLowerCase();
    if (status === 'succeeded') {
      if (task.content && task.content.video_url) videoUrl = String(task.content.video_url);
      if (!videoUrl) c.fail('the video task', { message: `succeeded but held no content.video_url (task ${taskId})` });
      break;
    }
    if (['failed', 'cancelled', 'canceled', 'expired'].includes(status)) {
      let why = '(no detail given)';
      if (task.error) why = task.error.message ? String(task.error.message) : JSON.stringify(task.error);
      c.fail('the video task', { message: `${status} (task ${taskId}): ${why}` });
    }
    // queued / running: keep waiting
  }

  // 3) Download the clip.
  try {
    await c.download(videoUrl, fullOut, 300);
  } catch (error) {
    c.fail('downloading the video', { error });
  }

  c.writeResult(fullOut, cost, (Date.now() - start) / 1000, model, 'video');
  c.exit(0);
}

if (c.isMain(import.meta.url)) c.runMain(main);
