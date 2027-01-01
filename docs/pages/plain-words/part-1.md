# In plain words, part 1

The website shows each text on the page of its function. The formulas, units and limits are in
[functions.md](../functions.md).

### weighted_l2_star_discrepancy_squared

**In plain words:** Tells you how unevenly a set of points covers a box, when some directions matter more than others. Use it to rank point sets for a model in which one input drives most of the result.

### weighted_centered_discrepancy_squared

**In plain words:** Tells you how unevenly a set of points fills a box, judged from the middle of the box. Use it to compare two point sets when some inputs count more, such as price against a minor option.

### symmetric_discrepancy_squared

**In plain words:** Gives a score for how badly a set of points covers a box, counting boxes that are mirrored around the middle. A low score means an even spread. Use it to pick the better of two sample plans.

### unanchored_discrepancy_squared

**In plain words:** Gives a score for how badly a set of points covers a box, counting every sub-box, wherever it sits. A low score means an even spread. Use it to check a sample plan that has no favored corner.

### star_discrepancy_1d

**In plain words:** Finds the largest gap between the share of points you see and the share you should see, for points on a line. Use it to check that readings along a ruler or a time line are spread evenly.

### star_discrepancy_2d

**In plain words:** Finds the largest gap between the share of points you see and the share you should see, for points on a flat square. Use it to check that samples on a map or a sheet are spread evenly.

### cbc_generator

**In plain words:** Builds a list of whole numbers that sets the shape of a regular grid of sample points, one step at a time. Use it when you want a good grid for a model whose inputs differ in weight.

### lattice_criterion

**In plain words:** Gives a quality score to a ready-made list of grid numbers. A lower score means the grid points spread better. Use it to compare two grids before you spend time on a long run.

### embedded_lattice_point

**In plain words:** Gives one point of a regular grid family, in which each larger grid contains the smaller ones. Use it when you may need to add more samples later and want to keep all the earlier ones.

### embedded_lattice_point_u64

**In plain words:** Gives the same point of a nested grid family, but as exact whole numbers and not as decimals. Use it when you must compare points exactly, or when you want to do your own conversion.

### digital_shift_sobol_point

**In plain words:** Gives one point of a well-spread sample sequence, moved by a random but repeatable amount. Use it when you need several different runs of the same plan, for example to estimate your error.

### lms_sobol_point_u64

**In plain words:** Gives one point of a well-spread sample sequence after the digits are mixed and shifted by a repeatable key, as exact whole numbers. Use it when you need all the bits, for example for a later exact step.

### lms_sobol_point

**In plain words:** Gives one point of a well-spread sample sequence after the digits are mixed and shifted by a repeatable key, as ordinary decimals. Use it to draw a fresh random-like plan for a risk or price estimate.

### permuted_radical_inverse

**In plain words:** Gives one number between zero and one from a counter, with the digits reshuffled in a repeatable way. Use it to build one axis of a sample plan, or to break a pattern that shows up in the plain version.

### permuted_halton_point

**In plain words:** Gives one full point of a spread-out sample plan, with the digits of each axis reshuffled in a repeatable way. Use it when a plain plan shows stripes in a chart and you want the stripes gone.

### interlaced_sobol_point_u64

**In plain words:** Gives one point of a sample sequence whose axes are woven together for smoother functions, as exact whole numbers. Use it when your model is very smooth and you need every bit of the answer.

### interlaced_sobol_point

**In plain words:** Gives one point of a sample sequence whose axes are woven together for smoother functions, as ordinary decimals. Use it when your model is very smooth and you want faster gains from each added sample.
