# pdf-extract-cli

I liked the output of the awesome [pdf-extract lib](https://github.com/jrmuizel/pdf-extract) better than my default `pdftotext` cli (from poppler utils). So this is just a wrapper.

```sh
pdfextract <file.pdf> [out.txt | -]    # default: <file>.txt
pdfextract -f 2 -l 5 <file.pdf> -      # pages 2-5 to stdout
```

Run `pdfextract --help` for all options.
