# Sources

Facts in the video that are not our own measurements come from these.

- **Intel 64 and IA-32 Architectures Optimization Reference Manual**, Volume 1, document 248966-048:
  https://cdrdv2-public.intel.com/671488/248966-Software-Optimization-Manual-V1-048.pdf
  Cache sizes and
  latencies of this processor design (Table 2-14), the parts of a core and its four arithmetic units (Figure 2-8,
  Tables 2-11 and 2-12), the shared level-three cache (section 2.6).
- **Intel 64 and IA-32 Architectures Software Developer's Manual**, combined volumes, document 325462-093:
  https://www.intel.com/content/www/us/en/developer/articles/technical/intel-sdm.html
  The ADD and
  CMP instructions (Volume 2A), the flags and conditional jumps (Volume 1, 3.4.3), the instruction pointer (Volume 1, 3.5),
  the four-bit register field (Volume 2A, Table 2-4).
- **Dive into Systems**, Matthews, Newhall and Webb: https://diveintosystems.org/book/
  Registers, the ALU and the control unit
  (chapter 5); memory, cache, tags, hits and misses, and row against column order (chapter 11).
- **Operating Systems: Three Easy Pieces**, Arpaci-Dusseau and Arpaci-Dusseau, chapter on translation lookaside buffers:
  https://pages.cs.wisc.edu/~remzi/OSTEP/vm-tlbs.pdf
  Spatial locality.
- **Microsoft Learn, "x64 architecture"**:
  https://learn.microsoft.com/en-us/windows-hardware/drivers/debugger/x64-architecture
  The sixteen general-purpose 64-bit registers.
- **Intel product page for the Core i5-8265U** (product 149088):
  https://www.intel.com/content/www/us/en/products/sku/149088/intel-core-i58265u-processor-6m-cache-up-to-3-90-ghz/specifications.html
  Launch date, segment and core count.
