$input = json_decode(stream_get_contents(STDIN), true, flags: JSON_THROW_ON_ERROR);
require $input['autoload'];
$request = $input['request'];
$config = $input['config'];
$options = $request['options'];

if ($input['engine'] === 'Dompdf') {
    $settings = new \Dompdf\Options;
    $settings->setIsRemoteEnabled($config['is_remote_enabled'] ?? false);
    foreach (['chroot', 'font_dir', 'font_cache'] as $key) {
        if (isset($config[$key])) {
            $settings->set($key, $config[$key]);
        }
    }
    $dompdf = new \Dompdf\Dompdf($settings);
    $html = $request['html'];
    $header = $request['header_html'] ?? '';
    $footer = $request['footer_html'] ?? '';
    $html = preg_match('/<body\b[^>]*>/i', $html)
        ? preg_replace_callback('/<body\b[^>]*>/i', fn ($match) => $match[0].'<div class="pdf-header">'.$header.'</div>', $html, 1)
        : '<div class="pdf-header">'.$header.'</div>'.$html;
    $html .= '<div class="pdf-footer">'.$footer.'</div>';
    if ($margins = $options['margins']) {
        $unit = ['Pixel' => 'px', 'Inch' => 'in', 'Centimeter' => 'cm', 'Millimeter' => 'mm'][$margins['unit']];
        $html = '<style>@page { margin: '.$margins['top'].$unit.' '.$margins['right'].$unit.' '.$margins['bottom'].$unit.' '.$margins['left'].$unit.'; }</style>'.$html;
    }
    $paper = $options['paper_size'];
    if ($paper) {
        $factor = ['Pixel' => 0.75, 'Inch' => 72, 'Centimeter' => 72 / 2.54, 'Millimeter' => 72 / 25.4][$paper['unit']];
        $dompdf->setPaper([0, 0, $paper['width'] * $factor, $paper['height'] * $factor], strtolower($options['orientation']));
    } else {
        $dompdf->setPaper(strtolower($options['format'] ?? 'Letter'), strtolower($options['orientation']));
    }
    $dompdf->loadHtml($html);
    $dompdf->render();
    echo $dompdf->output();
    return;
}

$class = $input['engine'] === 'Lambda' ? \Wnx\SidecarBrowsershot\BrowsershotLambda::class : \Spatie\Browsershot\Browsershot::class;
$browser = $class::html($request['html'])->showBackground();
foreach ($input['pdf_options'] as $key => $value) {
    $browser->setOption($key, $value);
}
foreach (['node_binary' => 'setNodeBinary', 'npm_binary' => 'setNpmBinary', 'include_path' => 'setIncludePath', 'chrome_path' => 'setChromePath', 'node_modules_path' => 'setNodeModulePath', 'bin_path' => 'setBinPath', 'temp_path' => 'setCustomTempPath'] as $key => $method) {
    if (isset($config[$key])) {
        $browser->{$method}($config[$key]);
    }
}
if ($config['no_sandbox'] ?? false) {
    $browser->noSandbox();
}
if ($config['write_options_to_file'] ?? false) {
    $browser->writeOptionsToFile();
}
if ($remote = ($config['remote_instance'] ?? null)) {
    $browser->setRemoteInstance($remote['host'], $remote['port']);
}
if ($ready = $options['readiness']) {
    $browser->waitForFunction($ready['expression'], null, $ready['timeout_ms']);
}
echo ($input['output'] ?? 'pdf') === 'png'
    ? $browser->setScreenshotType('png')->screenshot()
    : $browser->pdf();
