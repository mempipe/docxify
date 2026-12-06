# Pictures under a host's image styles: decisions

## Method

The browser check `host_styles` opens `fixtures/generated/anchored-image.docx`, which holds one inline picture and two anchored ones. It measures each drawn picture, adds Tailwind's base rules for images to the page, and measures again:

```css
img { display: block; vertical-align: middle; max-width: 100%; height: auto }
```

Before the fix, the inline picture went from 96 by 96 pixels to 0 by 96. The anchored pictures kept their size, because the layer that holds them is as wide as the page.

## Decisions

### D1 — The editor resets only `max-width` on its pictures

Proposed: awaiting operator approval.

The editor's page styles give `.pages img` `max-width: none`. They set nothing else for a host's sake.

Answers the issue's request to check "other properties that base style sheets commonly set on `img`, such as `height: auto` and `display: block`":

- `height: auto` loses to the picture's inline `height`, as every property set inline does. The check shows the height unchanged.
- `display: block` changes nothing, because a picture is absolutely positioned and so is displayed as a block anyway.
- `vertical-align` has no effect on an absolutely positioned element.

So of the properties checked, only `max-width` changes a picture. A host's `height` loses to the inline one. A host's `display` and `vertical-align` reach the picture but have no effect on it.

The editor sets only a picture's position, width and height inline. A host rule for any other property still reaches its pictures. A rule for `padding`, `border` or `margin` changes where a picture is drawn or how much room it takes. Tailwind's base rules set none of these in a way that does. Its `border: 0 solid` adds no width. A host that sets them on every image can scope those rules away from the editor.

The rule's selector, `.pages img`, outranks a host's `img`. A host rule with a class or an ID, such as `.prose img`, could still win. Nobody has reported that, and a host that writes one can scope it away from the editor.
