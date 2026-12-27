# Change a pointing gesture with the mouse

[![A jade glove with brass rings and a star on the back](jade-glove.png)](jade-glove.png)

Open the [original PNG card](jade-glove.png) with a Studio build that includes **Hold in clip**. Drag the file onto the Studio window. The card keeps its default name, **Clay**, and opens with the hand spread. You can scrub through the six-second pointing gesture, change how the joints move, or paint over the star.

1. Choose **Build → Rig → Clips**. Click **Key 4** at three seconds. Only the index finger points.
2. Click **Key 1**, then **Edit pose**. This is the open hand you want the middle finger to keep.
3. In the joint list, click **Joint.02**, the base of the middle finger. Click **Hold in clip**.
4. Compare **Joint only** with **Branch**. Holding the base alone leaves the second knuckle free to curl. Choose **Branch**, then switch between **Original** and **With hold** to compare the same instant. You can also play the motion here.
5. Click **Apply hold**. Play the clip. Two fingers now point while the remaining fingers curl. One **Undo** restores the whole gesture.

**Cancel** returns to the working pose. **Apply hold** changes the current age. To match the program below on this card, use **Apply to all ages** and confirm. This replaces the other four forms. Keep a copy first if you have changed them separately.

## Repeat with the CLI

From the repository root, run the [single edit](two-fingers.fedit) on the original card. This writes a second editable card.

```sh
ferracotta --open examples/rigging/jade-glove.png --apply examples/rigging/two-fingers.fedit --export two-fingers.png
ferracotta --open two-fingers.png --rig-view clips
```

Each finger starts at **Root**. The index follows **Joint.01 → Joint.06 → Joint.11**. The middle follows **Joint.02 → Joint.07 → Joint.12**. The hold copies the bends from the working pose into the saved keys of **Clip 1**. Other clips, joint positions, skin weights and finishes stay the same.
