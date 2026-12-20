<script setup lang="ts">
import '~/assets/css/docs.css'

useHead({
  title: 'BORR — documentation',
})
</script>

<template>
  <div class="wrap">
    <h1>Documentation</h1>
    <p class="lead">BORR keeps the meaning of a file and writes one sealed archive. The key is required to pack and to open.</p>

    <h2>What BORR does</h2>
    <p>BORR is a procedural archiver. It stores what the content means, then seals the archive. A text file of 2.10 MB becomes 0.19 MB. On the same text, 7-zip writes 0.62 MB and ZIP writes 0.79 MB.</p>
    <p>Text restore keeps the meaning. The wording may change. Picture, audio, and video follow the same idea: objects, events, and relations become a compact record. Those three kinds are not yet measured against 7-zip or ZIP.</p>

    <h2>Privacy and the key</h2>
    <p>BORR does not know what you store. There is no back door. Nobody else gets the content.</p>
    <p>The key is mandatory. BORR cannot pack without a key and cannot open without a key. You hand the key to your recipient. They unpack the archive. Without the key, the archive is worthless.</p>
    <p>The sealed file uses AES-256-CTR and HMAC-SHA256. The key is derived from the password with PBKDF2-HMAC-SHA256.</p>

    <h2>The passage</h2>
    <p>The core is named after Dante. Each layer keeps a different part of the meaning.</p>
    <ul>
      <li><strong>Styx</strong> is the meaning capsule. It holds the rule that restores the content.</li>
      <li><strong>Charon</strong> carries the stream across Styx. The tokens are the fare.</li>
      <li><strong>Dante</strong> is the main packing pass.</li>
      <li><strong>Virgil</strong> leads the significant layout.</li>
      <li><strong>Beatrice</strong> keeps the residual layout.</li>
      <li><strong>Minos</strong> judges the stream at the entrance.</li>
      <li><strong>Canto</strong> finds a repeated span.</li>
      <li><strong>Terza Rima</strong> finds a repeat by coordinate.</li>
      <li><strong>Purgatorio</strong> packs the leftover.</li>
      <li><strong>Paradiso</strong> normalizes the residual.</li>
      <li><strong>Inferno</strong> mixes the weights. The circles of canon run from Limbo to Violence.</li>
      <li><strong>Malebolge</strong> gathers the words of the text into a dictionary.</li>
    </ul>

    <h2>Command line</h2>
    <p>Two programs do the work. <code>borr-pack</code> only packs. <code>borr-unpack</code> only unpacks. On this machine they live in <code>borr-desktop/release/</code>.</p>

    <h3>Pack</h3>
    <pre>borr-pack &lt;path&gt; --key &lt;password&gt; [--out file.borr]</pre>
    <p><code>--key</code> is required. The path may be a file or a folder. If you omit <code>--out</code>, BORR writes <code>&lt;name&gt;.borr</code> next to the source. The packer writes only the archive.</p>
    <pre>./borr-desktop/release/borr-pack ./notes --key "your-key"
./borr-desktop/release/borr-pack ./notes --key "your-key" --out ./notes.borr</pre>

    <h3>Unpack</h3>
    <pre>borr-unpack &lt;file.borr&gt; --key &lt;password&gt; [--out folder]</pre>
    <p><code>--key</code> is required. If you omit <code>--out</code>, BORR writes a folder named <code>&lt;archive-stem&gt;-unpacked</code> next to the archive. The unpacker always writes <code>unpack.log</code> in that folder.</p>
    <pre>./borr-desktop/release/borr-unpack ./notes.borr --key "your-key"
./borr-desktop/release/borr-unpack ./notes.borr --key "your-key" --out ./restored</pre>

    <h3>Help and flags</h3>
    <pre>borr-pack --help
borr-unpack --help</pre>
    <p>Flags may be written as <code>--key value</code> or <code>--key=value</code>, and the same for <code>--out</code>. An empty key is rejected. A wrong key does not open the archive.</p>

    <h3>Result and limits</h3>
    <ul>
      <li>A successful pack prints the archive path and size.</li>
      <li>A successful unpack prints the output folder, the log path, and the restored files.</li>
      <li>Exit code 0 means success. Exit code 1 means the run failed. Exit code 2 means the command line was incomplete.</li>
      <li>A run stops after one hour.</li>
    </ul>

    <h2>The local app</h2>
    <p>The Download button opens the app page. The page has two tabs, Packer and Unpacker. Each tab asks for a path and a key. The Nuxt server calls the same packer and unpacker. An empty key is refused.</p>
    <p class="note">Start the site with <code>npm run dev</code> in <code>site/</code>, then open the local URL Nuxt prints.</p>
  </div>
</template>
