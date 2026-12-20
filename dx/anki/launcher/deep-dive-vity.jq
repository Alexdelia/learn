$key[0] as $key
| .[$key.presetList] = ((.[$key.presetList] // {}) + {($key.presetName): $preset[0]})
| reduce $key.selected[] as $name (.; .[$name] = $key.presetName)
| . + $key.override + $color[0]
