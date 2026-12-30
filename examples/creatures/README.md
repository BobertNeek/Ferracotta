# Sample creatures

**Pip** and **Bramble** have articulated arms and legs. Open **Ochre** or **Forest** to see the imported sculpts that supplied some of their parts.

[Download all seven cards and 21 curated parts](https://bobertneek.github.io/Ferracotta/Ferracotta-Examples.zip) or use the individual card links below. Open them in [Ferracotta Studio 0.2.0](https://github.com/BobertNeek/Ferracotta/releases/tag/v0.2.0). The 0.1.0 release predates the eyes, paws and other parts used on the walking bodies.

To open the collection without mixing it into your own library, unzip the download and run this from the **Creatures** folder. Press **G** to switch between the seven cards. You can also drop any PNG from `Library/Sculptiary` onto Studio.

```sh
ferracotta --library Library --open Library/Sculptiary/Pip.png
```

| [![Nova with goggles and a flying scarf](Nova.png)](Nova.png) | [![Riptide with a curling blue mane](Riptide.png)](Riptide.png) | [![Caldera spreading ember-edged wings](Caldera.png)](Caldera.png) |
| --- | --- | --- |
| [Nova](Nova.png) is a human sky courier with Pilot Boots and a hand-sculpted male form. Try the [face](Parts/nova-face.fpart), [hair with goggles](Parts/nova-hair.fpart) and [compass scarf](Parts/nova-scarf.fpart). | [Riptide](Riptide.png) is a horse with a breaking wave for a mane. Reuse the [blazed head](Parts/riptide-head.fpart), [mane](Parts/riptide-mane.fpart) and [seafoam tail](Parts/riptide-tail.fpart). | [Caldera](Caldera.png) is a volcanic dragon. Try the [basalt head](Parts/caldera-head.fpart), [swept horns](Parts/caldera-horn.fpart) and [furnace wings](Parts/caldera-wing.fpart). |

| Whole model | Rebuilt for Test Drive |
| --- | --- |
| [![Ochre with wide ears and a cream belly](https://raw.githubusercontent.com/BobertNeek/Ferracotta/main/docs/ochre.png)](Ochre.png) | [![Pip with a golden tuft and a lifted tail](https://raw.githubusercontent.com/BobertNeek/Ferracotta/main/docs/pip.png)](Pip.png) |
| [Ochre.png](Ochre.png) has 12 attachments. Try adjusting a brow or the angle of an ear. | [Pip.png](Pip.png) combines Ochre’s ears, crest and tail with the Whisker smile and Relaxed paws. Try a wave in Test Drive. |
| [![Forest with a mane and a broad tail](https://raw.githubusercontent.com/BobertNeek/Ferracotta/main/docs/forest.png)](Forest.png) | [![Bramble with a rust-colored mask and a ringed tail](https://raw.githubusercontent.com/BobertNeek/Ferracotta/main/docs/bramble.png)](Bramble.png) |
| [Forest.png](Forest.png) has 10 attachments, including jointed arms and legs. Moving the head carries the eyes, ears, eyelids and combined hair and beard. Try changing the coat, then painting the eyelids with **Part Finish**. | [Bramble.png](Bramble.png) uses Forest’s ears, crown, neck ruff and plume. The coat and tail markings are new. |

## Try a part

1. Click the Sculptiary icon and choose one of the featured creatures, or drop the original PNG file into Studio. The portrait carries the editable geometry for all five forms. A screenshot or a resized copy loses that data.
2. Pick a category in the tray and drag a sample part onto the creature. You can also drop any file from [Parts](Parts/) into Studio. A left or right piece can supply a mirrored pair.
3. Click the arrow into the tray (**Ctrl + P**) to keep a reshaped part, or the export arrow (**Ctrl + Shift + S**) to save a new card. Use **Command** on macOS.

From the source checkout’s `examples/creatures` folder, you can inspect a card or place an ear on a bare spine.

```sh
ferracotta --open Forest.png --inspect
ferracotta --starter blank --attach Parts/pip-ear.fpart --export ears.png
```

## What came across from Blender

Studio used the visible meshes and fitted a spine. We reviewed the face groups, gave the reusable pieces names, adjusted pigments and added contact shading. Forest uses tapered geometry for the masked fur and small highlights on the eyes. The original shaders, lights, armatures and animation clips stay in Blender.

A sculpted foot keeps its shape and pose. A procedural leg supplies joints and a walking cycle. Open either pair to compare the two approaches. You can edit the cards and use their parts in a game without installing Blender.

The cards and parts are available under [MIT](https://github.com/BobertNeek/Ferracotta/blob/main/LICENSE-MIT) or [Apache-2.0](https://github.com/BobertNeek/Ferracotta/blob/main/LICENSE-APACHE), at your option.
