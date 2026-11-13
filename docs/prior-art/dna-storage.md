# Prior art: DNA data storage and DNA-inspired retrieval

Status: reference notes, written 2026-11-14. Not a design and not a dependency. Raised by the owner's question whether FAUNA could store knowledge "the way DNA stores it". The open question is [R-12](../research.md#r-12--should-faunas-records-carry-content-fingerprints-and-checksums-like-dna-storage-error-correction).

## Sources

- "Random access and semantic search in DNA data storage enabled by Cas9 and machine-guided design", *Nature Communications*, 2025-07-10 ([article](https://www.nature.com/articles/s41467-025-61264-5), read live 2026-11-14). Its code: [uwmisl/cas9-similarity-search](https://github.com/uwmisl/cas9-similarity-search) (1 star) and [uwmisl/cas9-random-access](https://github.com/uwmisl/cas9-random-access) (0 stars), Jupyter notebooks, last pushed 2025-05-23 (`gh api`, live, 2026-11-14).
- "Molecular-level similarity search brings computing to DNA data storage" (2021, [PubMed 34362913](https://pubmed.ncbi.nlm.nih.gov/34362913/)). The live fetch was refused by the site on 2026-11-14, so its details here are **unverified**.
- The background below (encoding, addresses, primers, error correction) comes from a summary the owner pasted on 2026-11-14, which cites [Bornholt et al., ASPLOS 2016](https://www.cs.utexas.edu/~bornholt/dnastorage-asplos16/) and a [Cambridge course paper](https://www.cl.cam.ac.uk/teaching//2526/Bioinfo/papers/DNA_storage.pdf). Those two were not re-read here.

## What it is

Digital files are turned into strings of the letters A, C, G and T, cut into short strands that each carry an address, protected with error-correction data, and then made into real molecules. To read a file, short matching pieces called primers copy only the strands for that file, a sequencer reads them, and software puts the file back together from the addresses and fixes errors. It is an archive: writing and reading are lab processes, not something an agent can query in milliseconds.

The 2025 paper went further: a neural network turned image features into DNA addresses so that similar images sit near each other, and Cas9 pulled out the related strands. As read live: 1.74 million images were mapped to 457 address sequences, five queries were tested in the lab, embeddings were used to make the addresses, and the authors report a false negative and some dissimilar images retrieved.

## Lessons for FAUNA

| # | DNA idea | FAUNA disposition |
|---|---|---|
| 1 | Every strand carries an address. | **Already have:** every record has an id, and reads return ids first (FR-63). |
| 2 | Primers fetch only the wanted file, not the whole pool. | **Already have:** index-first lookups; the reminder word index pays per firing, not per item held. |
| 3 | Error-correction data lets a damaged strand be repaired or at least detected. | **Missing.** Records carry no content fingerprint or checksum. Raised as R-12. |
| 4 | The same content written twice gets the same address. | **Open, with a trap.** Content addressing would merge duplicates, but FAUNA keeps principals and audiences apart (D-058), and a fingerprint of a short erased text can be guessed, so it would be erasure residue (FR-25). Part of R-12. |
| 5 | Similarity search by molecule. | **Rejected.** It still needs embeddings to make the addresses, and it runs in a lab. |
| 6 | Store FAUNA's data in real DNA. | **Rejected.** Archive speed; agent memory needs instant reads. |
| 7 | "Addressable units + keywords + a relationship graph, no vectors" (the pasted design). | **Already FAUNA's design:** ids, scope and validity, provenance, versions that never overwrite, FTS keyword search, verified transitions (P03) and the places graph (P09). |
