! Fortran binding of the ricemath-qmc C library (capi/include/ricemath_qmc.h).
! Every function returns a status: 0 is success, else the C error code. Nothing stops the program.
! Unsigned C integers are passed as signed integers of the same size with the same bits.
module ricemath_qmc
  use, intrinsic :: iso_c_binding
  implicit none
  private
  integer(c_int32_t), parameter, public :: QMC_OK = 0, QMC_INVALID_INPUT = 1, QMC_LENGTH_MISMATCH = 2, &
    QMC_NULL_POINTER = 3, QMC_PANIC = 4, QMC_UNKNOWN_ERROR = 5
  integer, parameter, public :: QMC_MAX_DIMENSION = 1000, QMC_SOBOL_TABLE_CAPACITY = 64
  type, bind(C), public :: qmc_fraction
    integer(c_int64_t) :: num_lo, num_hi, den_lo, den_hi
  end type qmc_fraction
  type, bind(C), public :: qmc_sobol_table
    integer(c_int64_t) :: storage(4097)
  end type qmc_sobol_table
  interface
    function c_error_kind(code) bind(C, name="rm_qmc_error_kind") result(r)
      import
      integer(c_int32_t), value :: code
      integer(c_int32_t) :: r
    end function c_error_kind
    function c_error_kind_name(code) bind(C, name="rm_qmc_error_kind_name") result(r)
      import
      integer(c_int32_t), value :: code
      type(c_ptr) :: r
    end function c_error_kind_name
    function c_version() bind(C, name="rm_qmc_version") result(r)
      import
      type(c_ptr) :: r
    end function c_version
    function c_strlen(s) bind(C, name="strlen") result(n)
      import
      type(c_ptr), value :: s
      integer(c_size_t) :: n
    end function c_strlen
    function c_radical_inverse(n, base, out, detail) bind(C, name="rm_qmc_radical_inverse") result(r)
      import
      integer(c_int32_t) :: r
      integer(c_int64_t), value :: n
      integer(c_int32_t), value :: base
      real(c_double), intent(out) :: out
      type(c_ptr), value :: detail
    end function c_radical_inverse
    function c_radical_inverse_f32(n, base, out, detail) bind(C, name="rm_qmc_radical_inverse_f32") result(r)
      import
      integer(c_int32_t) :: r
      integer(c_int64_t), value :: n
      integer(c_int32_t), value :: base
      real(c_float), intent(out) :: out
      type(c_ptr), value :: detail
    end function c_radical_inverse_f32
    function c_van_der_corput(n, out, detail) bind(C, name="rm_qmc_van_der_corput") result(r)
      import
      integer(c_int32_t) :: r
      integer(c_int64_t), value :: n
      real(c_double), intent(out) :: out
      type(c_ptr), value :: detail
    end function c_van_der_corput
    function c_van_der_corput_f32(n, out, detail) bind(C, name="rm_qmc_van_der_corput_f32") result(r)
      import
      integer(c_int32_t) :: r
      integer(c_int64_t), value :: n
      real(c_float), intent(out) :: out
      type(c_ptr), value :: detail
    end function c_van_der_corput_f32
    function c_unit_from_u64(x, out, detail) bind(C, name="rm_qmc_unit_from_u64") result(r)
      import
      integer(c_int32_t) :: r
      integer(c_int64_t), value :: x
      real(c_double), intent(out) :: out
      type(c_ptr), value :: detail
    end function c_unit_from_u64
    function c_unit_from_u64_f32(x, out, detail) bind(C, name="rm_qmc_unit_from_u64_f32") result(r)
      import
      integer(c_int32_t) :: r
      integer(c_int64_t), value :: x
      real(c_float), intent(out) :: out
      type(c_ptr), value :: detail
    end function c_unit_from_u64_f32
    function c_radical_inverse_exact(n, base, out, detail) bind(C, name="rm_qmc_radical_inverse_exact") result(r)
      import
      integer(c_int32_t) :: r
      integer(c_int64_t), value :: n
      integer(c_int32_t), value :: base
      type(qmc_fraction), intent(out) :: out
      type(c_ptr), value :: detail
    end function c_radical_inverse_exact
    function c_nth_prime(j, out, detail) bind(C, name="rm_qmc_nth_prime") result(r)
      import
      integer(c_int32_t) :: r
      integer(c_size_t), value :: j
      integer(c_int32_t), intent(out) :: out
      type(c_ptr), value :: detail
    end function c_nth_prime
    function c_halton_point(n, out, out_len, detail) bind(C, name="rm_qmc_halton_point") result(r)
      import
      integer(c_int32_t) :: r
      integer(c_int64_t), value :: n
      real(c_double), intent(out), dimension(*) :: out
      integer(c_size_t), value :: out_len
      type(c_ptr), value :: detail
    end function c_halton_point
    function c_halton_point_f32(n, out, out_len, detail) bind(C, name="rm_qmc_halton_point_f32") result(r)
      import
      integer(c_int32_t) :: r
      integer(c_int64_t), value :: n
      real(c_float), intent(out), dimension(*) :: out
      integer(c_size_t), value :: out_len
      type(c_ptr), value :: detail
    end function c_halton_point_f32
    function c_mix64(x, out, detail) bind(C, name="rm_qmc_mix64") result(r)
      import
      integer(c_int32_t) :: r
      integer(c_int64_t), value :: x
      integer(c_int64_t), intent(out) :: out
      type(c_ptr), value :: detail
    end function c_mix64
    function c_dimension_seed(seed, j, out, detail) bind(C, name="rm_qmc_dimension_seed") result(r)
      import
      integer(c_int32_t) :: r
      integer(c_int64_t), value :: seed
      integer(c_size_t), value :: j
      integer(c_int64_t), intent(out) :: out
      type(c_ptr), value :: detail
    end function c_dimension_seed
    function c_owen_van_der_corput(n, seed, out, detail) bind(C, name="rm_qmc_owen_van_der_corput") result(r)
      import
      integer(c_int32_t) :: r
      integer(c_int64_t), value :: n
      integer(c_int64_t), value :: seed
      real(c_double), intent(out) :: out
      type(c_ptr), value :: detail
    end function c_owen_van_der_corput
    function c_owen_van_der_corput_f32(n, seed, out, detail) bind(C, name="rm_qmc_owen_van_der_corput_f32") result(r)
      import
      integer(c_int32_t) :: r
      integer(c_int64_t), value :: n
      integer(c_int64_t), value :: seed
      real(c_float), intent(out) :: out
      type(c_ptr), value :: detail
    end function c_owen_van_der_corput_f32
    function c_owen_scramble_u64(x, seed, out, detail) bind(C, name="rm_qmc_owen_scramble_u64") result(r)
      import
      integer(c_int32_t) :: r
      integer(c_int64_t), value :: x
      integer(c_int64_t), value :: seed
      integer(c_int64_t), intent(out) :: out
      type(c_ptr), value :: detail
    end function c_owen_scramble_u64
    function c_scrambled_radical_inverse(n, base, seed, out, detail) bind(C, name="rm_qmc_scrambled_radical_inverse") result(r)
      import
      integer(c_int32_t) :: r
      integer(c_int64_t), value :: n
      integer(c_int32_t), value :: base
      integer(c_int64_t), value :: seed
      real(c_double), intent(out) :: out
      type(c_ptr), value :: detail
    end function c_scrambled_radical_inverse
    function c_scrambled_radical_inverse_f32(n, base, seed, out, detail) bind(C, name="rm_qmc_scrambled_radical_inverse_f32") result(r)
      import
      integer(c_int32_t) :: r
      integer(c_int64_t), value :: n
      integer(c_int32_t), value :: base
      integer(c_int64_t), value :: seed
      real(c_float), intent(out) :: out
      type(c_ptr), value :: detail
    end function c_scrambled_radical_inverse_f32
    function c_scrambled_halton_point(n, seed, out, out_len, detail) bind(C, name="rm_qmc_scrambled_halton_point") result(r)
      import
      integer(c_int32_t) :: r
      integer(c_int64_t), value :: n
      integer(c_int64_t), value :: seed
      real(c_double), intent(out), dimension(*) :: out
      integer(c_size_t), value :: out_len
      type(c_ptr), value :: detail
    end function c_scrambled_halton_point
    function c_scrambled_halton_point_f32(n, seed, out, out_len, detail) bind(C, name="rm_qmc_scrambled_halton_point_f32") result(r)
      import
      integer(c_int32_t) :: r
      integer(c_int64_t), value :: n
      integer(c_int64_t), value :: seed
      real(c_float), intent(out), dimension(*) :: out
      integer(c_size_t), value :: out_len
      type(c_ptr), value :: detail
    end function c_scrambled_halton_point_f32
    function c_leaped_halton_point(n, leap, out, out_len, detail) bind(C, name="rm_qmc_leaped_halton_point") result(r)
      import
      integer(c_int32_t) :: r
      integer(c_int64_t), value :: n
      integer(c_int64_t), value :: leap
      real(c_double), intent(out), dimension(*) :: out
      integer(c_size_t), value :: out_len
      type(c_ptr), value :: detail
    end function c_leaped_halton_point
    function c_leaped_halton_point_f32(n, leap, out, out_len, detail) bind(C, name="rm_qmc_leaped_halton_point_f32") result(r)
      import
      integer(c_int32_t) :: r
      integer(c_int64_t), value :: n
      integer(c_int64_t), value :: leap
      real(c_float), intent(out), dimension(*) :: out
      integer(c_size_t), value :: out_len
      type(c_ptr), value :: detail
    end function c_leaped_halton_point_f32
    function c_permuted_radical_inverse(n, base, seed, out, detail) bind(C, name="rm_qmc_permuted_radical_inverse") result(r)
      import
      integer(c_int32_t) :: r
      integer(c_int64_t), value :: n
      integer(c_int32_t), value :: base
      integer(c_int64_t), value :: seed
      real(c_double), intent(out) :: out
      type(c_ptr), value :: detail
    end function c_permuted_radical_inverse
    function c_permuted_radical_inverse_f32(n, base, seed, out, detail) bind(C, name="rm_qmc_permuted_radical_inverse_f32") result(r)
      import
      integer(c_int32_t) :: r
      integer(c_int64_t), value :: n
      integer(c_int32_t), value :: base
      integer(c_int64_t), value :: seed
      real(c_float), intent(out) :: out
      type(c_ptr), value :: detail
    end function c_permuted_radical_inverse_f32
    function c_permuted_halton_point(n, seed, out, out_len, detail) bind(C, name="rm_qmc_permuted_halton_point") result(r)
      import
      integer(c_int32_t) :: r
      integer(c_int64_t), value :: n
      integer(c_int64_t), value :: seed
      real(c_double), intent(out), dimension(*) :: out
      integer(c_size_t), value :: out_len
      type(c_ptr), value :: detail
    end function c_permuted_halton_point
    function c_permuted_halton_point_f32(n, seed, out, out_len, detail) bind(C, name="rm_qmc_permuted_halton_point_f32") result(r)
      import
      integer(c_int32_t) :: r
      integer(c_int64_t), value :: n
      integer(c_int64_t), value :: seed
      real(c_float), intent(out), dimension(*) :: out
      integer(c_size_t), value :: out_len
      type(c_ptr), value :: detail
    end function c_permuted_halton_point_f32
    function c_owen_sobol_point(n, seed, out, out_len, detail) bind(C, name="rm_qmc_owen_sobol_point") result(r)
      import
      integer(c_int32_t) :: r
      integer(c_int64_t), value :: n
      integer(c_int64_t), value :: seed
      real(c_double), intent(out), dimension(*) :: out
      integer(c_size_t), value :: out_len
      type(c_ptr), value :: detail
    end function c_owen_sobol_point
    function c_owen_sobol_point_f32(n, seed, out, out_len, detail) bind(C, name="rm_qmc_owen_sobol_point_f32") result(r)
      import
      integer(c_int32_t) :: r
      integer(c_int64_t), value :: n
      integer(c_int64_t), value :: seed
      real(c_float), intent(out), dimension(*) :: out
      integer(c_size_t), value :: out_len
      type(c_ptr), value :: detail
    end function c_owen_sobol_point_f32
    function c_digital_shift_sobol_point(n, seed, out, out_len, detail) bind(C, name="rm_qmc_digital_shift_sobol_point") result(r)
      import
      integer(c_int32_t) :: r
      integer(c_int64_t), value :: n
      integer(c_int64_t), value :: seed
      real(c_double), intent(out), dimension(*) :: out
      integer(c_size_t), value :: out_len
      type(c_ptr), value :: detail
    end function c_digital_shift_sobol_point
    function c_digital_shift_sobol_point_f32(n, seed, out, out_len, detail) bind(C, name="rm_qmc_digital_shift_sobol_point_f32") result(r)
      import
      integer(c_int32_t) :: r
      integer(c_int64_t), value :: n
      integer(c_int64_t), value :: seed
      real(c_float), intent(out), dimension(*) :: out
      integer(c_size_t), value :: out_len
      type(c_ptr), value :: detail
    end function c_digital_shift_sobol_point_f32
    function c_lms_sobol_point_u64(n, seed, out, out_len, detail) bind(C, name="rm_qmc_lms_sobol_point_u64") result(r)
      import
      integer(c_int32_t) :: r
      integer(c_int64_t), value :: n
      integer(c_int64_t), value :: seed
      integer(c_int64_t), intent(out), dimension(*) :: out
      integer(c_size_t), value :: out_len
      type(c_ptr), value :: detail
    end function c_lms_sobol_point_u64
    function c_lms_sobol_point(n, seed, out, out_len, detail) bind(C, name="rm_qmc_lms_sobol_point") result(r)
      import
      integer(c_int32_t) :: r
      integer(c_int64_t), value :: n
      integer(c_int64_t), value :: seed
      real(c_double), intent(out), dimension(*) :: out
      integer(c_size_t), value :: out_len
      type(c_ptr), value :: detail
    end function c_lms_sobol_point
    function c_lms_sobol_point_f32(n, seed, out, out_len, detail) bind(C, name="rm_qmc_lms_sobol_point_f32") result(r)
      import
      integer(c_int32_t) :: r
      integer(c_int64_t), value :: n
      integer(c_int64_t), value :: seed
      real(c_float), intent(out), dimension(*) :: out
      integer(c_size_t), value :: out_len
      type(c_ptr), value :: detail
    end function c_lms_sobol_point_f32
    function c_hammersley_point(i, n_points, out, out_len, detail) bind(C, name="rm_qmc_hammersley_point") result(r)
      import
      integer(c_int32_t) :: r
      integer(c_int64_t), value :: i
      integer(c_int64_t), value :: n_points
      real(c_double), intent(out), dimension(*) :: out
      integer(c_size_t), value :: out_len
      type(c_ptr), value :: detail
    end function c_hammersley_point
    function c_hammersley_point_f32(i, n_points, out, out_len, detail) bind(C, name="rm_qmc_hammersley_point_f32") result(r)
      import
      integer(c_int32_t) :: r
      integer(c_int64_t), value :: i
      integer(c_int64_t), value :: n_points
      real(c_float), intent(out), dimension(*) :: out
      integer(c_size_t), value :: out_len
      type(c_ptr), value :: detail
    end function c_hammersley_point_f32
    function c_halton_points(start, dim, out, out_len, detail) bind(C, name="rm_qmc_halton_points") result(r)
      import
      integer(c_int32_t) :: r
      integer(c_int64_t), value :: start
      integer(c_size_t), value :: dim
      real(c_double), intent(out), dimension(*) :: out
      integer(c_size_t), value :: out_len
      type(c_ptr), value :: detail
    end function c_halton_points
    function c_halton_points_f32(start, dim, out, out_len, detail) bind(C, name="rm_qmc_halton_points_f32") result(r)
      import
      integer(c_int32_t) :: r
      integer(c_int64_t), value :: start
      integer(c_size_t), value :: dim
      real(c_float), intent(out), dimension(*) :: out
      integer(c_size_t), value :: out_len
      type(c_ptr), value :: detail
    end function c_halton_points_f32
    function c_korobov_generator(a, n_points, out, out_len, detail) bind(C, name="rm_qmc_korobov_generator") result(r)
      import
      integer(c_int32_t) :: r
      integer(c_int64_t), value :: a
      integer(c_int64_t), value :: n_points
      integer(c_int64_t), intent(out), dimension(*) :: out
      integer(c_size_t), value :: out_len
      type(c_ptr), value :: detail
    end function c_korobov_generator
    function c_lattice_point(n, n_points, generator, generator_len, out, out_len, detail) bind(C, name="rm_qmc_lattice_point") result(r)
      import
      integer(c_int32_t) :: r
      integer(c_int64_t), value :: n
      integer(c_int64_t), value :: n_points
      integer(c_int64_t), intent(in), dimension(*) :: generator
      integer(c_size_t), value :: generator_len
      real(c_double), intent(out), dimension(*) :: out
      integer(c_size_t), value :: out_len
      type(c_ptr), value :: detail
    end function c_lattice_point
    function c_lattice_point_f32(n, n_points, generator, generator_len, out, out_len, detail) bind(C, name="rm_qmc_lattice_point_f32") result(r)
      import
      integer(c_int32_t) :: r
      integer(c_int64_t), value :: n
      integer(c_int64_t), value :: n_points
      integer(c_int64_t), intent(in), dimension(*) :: generator
      integer(c_size_t), value :: generator_len
      real(c_float), intent(out), dimension(*) :: out
      integer(c_size_t), value :: out_len
      type(c_ptr), value :: detail
    end function c_lattice_point_f32
    function c_shifted_lattice_point(n, n_points, generator, generator_len, shift, shift_len, out, out_len, detail) bind(C, name="rm_qmc_shifted_lattice_point") result(r)
      import
      integer(c_int32_t) :: r
      integer(c_int64_t), value :: n
      integer(c_int64_t), value :: n_points
      integer(c_int64_t), intent(in), dimension(*) :: generator
      integer(c_size_t), value :: generator_len
      real(c_double), intent(in), dimension(*) :: shift
      integer(c_size_t), value :: shift_len
      real(c_double), intent(out), dimension(*) :: out
      integer(c_size_t), value :: out_len
      type(c_ptr), value :: detail
    end function c_shifted_lattice_point
    function c_shifted_lattice_point_f32(n, n_points, generator, generator_len, shift, shift_len, out, out_len, detail) bind(C, name="rm_qmc_shifted_lattice_point_f32") result(r)
      import
      integer(c_int32_t) :: r
      integer(c_int64_t), value :: n
      integer(c_int64_t), value :: n_points
      integer(c_int64_t), intent(in), dimension(*) :: generator
      integer(c_size_t), value :: generator_len
      real(c_float), intent(in), dimension(*) :: shift
      integer(c_size_t), value :: shift_len
      real(c_float), intent(out), dimension(*) :: out
      integer(c_size_t), value :: out_len
      type(c_ptr), value :: detail
    end function c_shifted_lattice_point_f32
    function c_cbc_generator(n_points, weights, weights_len, out, out_len, work, work_len, criterion, detail) bind(C, name="rm_qmc_cbc_generator") result(r)
      import
      integer(c_int32_t) :: r
      integer(c_int64_t), value :: n_points
      real(c_double), intent(in), dimension(*) :: weights
      integer(c_size_t), value :: weights_len
      integer(c_int64_t), intent(out), dimension(*) :: out
      integer(c_size_t), value :: out_len
      real(c_double), intent(out), dimension(*) :: work
      integer(c_size_t), value :: work_len
      real(c_double), intent(out) :: criterion
      type(c_ptr), value :: detail
    end function c_cbc_generator
    function c_cbc_generator_f32(n_points, weights, weights_len, out, out_len, work, work_len, criterion, detail) bind(C, name="rm_qmc_cbc_generator_f32") result(r)
      import
      integer(c_int32_t) :: r
      integer(c_int64_t), value :: n_points
      real(c_float), intent(in), dimension(*) :: weights
      integer(c_size_t), value :: weights_len
      integer(c_int64_t), intent(out), dimension(*) :: out
      integer(c_size_t), value :: out_len
      real(c_float), intent(out), dimension(*) :: work
      integer(c_size_t), value :: work_len
      real(c_float), intent(out) :: criterion
      type(c_ptr), value :: detail
    end function c_cbc_generator_f32
    function c_lattice_criterion(n_points, generator, generator_len, weights, weights_len, out, detail) bind(C, name="rm_qmc_lattice_criterion") result(r)
      import
      integer(c_int32_t) :: r
      integer(c_int64_t), value :: n_points
      integer(c_int64_t), intent(in), dimension(*) :: generator
      integer(c_size_t), value :: generator_len
      real(c_double), intent(in), dimension(*) :: weights
      integer(c_size_t), value :: weights_len
      real(c_double), intent(out) :: out
      type(c_ptr), value :: detail
    end function c_lattice_criterion
    function c_lattice_criterion_f32(n_points, generator, generator_len, weights, weights_len, out, detail) bind(C, name="rm_qmc_lattice_criterion_f32") result(r)
      import
      integer(c_int32_t) :: r
      integer(c_int64_t), value :: n_points
      integer(c_int64_t), intent(in), dimension(*) :: generator
      integer(c_size_t), value :: generator_len
      real(c_float), intent(in), dimension(*) :: weights
      integer(c_size_t), value :: weights_len
      real(c_float), intent(out) :: out
      type(c_ptr), value :: detail
    end function c_lattice_criterion_f32
    function c_embedded_lattice_point(i, m_max, generator, generator_len, out, out_len, detail) bind(C, name="rm_qmc_embedded_lattice_point") result(r)
      import
      integer(c_int32_t) :: r
      integer(c_int64_t), value :: i
      integer(c_int32_t), value :: m_max
      integer(c_int64_t), intent(in), dimension(*) :: generator
      integer(c_size_t), value :: generator_len
      real(c_double), intent(out), dimension(*) :: out
      integer(c_size_t), value :: out_len
      type(c_ptr), value :: detail
    end function c_embedded_lattice_point
    function c_embedded_lattice_point_f32(i, m_max, generator, generator_len, out, out_len, detail) bind(C, name="rm_qmc_embedded_lattice_point_f32") result(r)
      import
      integer(c_int32_t) :: r
      integer(c_int64_t), value :: i
      integer(c_int32_t), value :: m_max
      integer(c_int64_t), intent(in), dimension(*) :: generator
      integer(c_size_t), value :: generator_len
      real(c_float), intent(out), dimension(*) :: out
      integer(c_size_t), value :: out_len
      type(c_ptr), value :: detail
    end function c_embedded_lattice_point_f32
    function c_embedded_lattice_point_u64(i, m_max, generator, generator_len, out, out_len, detail) bind(C, name="rm_qmc_embedded_lattice_point_u64") result(r)
      import
      integer(c_int32_t) :: r
      integer(c_int64_t), value :: i
      integer(c_int32_t), value :: m_max
      integer(c_int64_t), intent(in), dimension(*) :: generator
      integer(c_size_t), value :: generator_len
      integer(c_int64_t), intent(out), dimension(*) :: out
      integer(c_size_t), value :: out_len
      type(c_ptr), value :: detail
    end function c_embedded_lattice_point_u64
    function c_sobol_point(n, out, out_len, detail) bind(C, name="rm_qmc_sobol_point") result(r)
      import
      integer(c_int32_t) :: r
      integer(c_int64_t), value :: n
      real(c_double), intent(out), dimension(*) :: out
      integer(c_size_t), value :: out_len
      type(c_ptr), value :: detail
    end function c_sobol_point
    function c_sobol_point_f32(n, out, out_len, detail) bind(C, name="rm_qmc_sobol_point_f32") result(r)
      import
      integer(c_int32_t) :: r
      integer(c_int64_t), value :: n
      real(c_float), intent(out), dimension(*) :: out
      integer(c_size_t), value :: out_len
      type(c_ptr), value :: detail
    end function c_sobol_point_f32
    function c_sobol_point_u64(n, out, out_len, detail) bind(C, name="rm_qmc_sobol_point_u64") result(r)
      import
      integer(c_int32_t) :: r
      integer(c_int64_t), value :: n
      integer(c_int64_t), intent(out), dimension(*) :: out
      integer(c_size_t), value :: out_len
      type(c_ptr), value :: detail
    end function c_sobol_point_u64
    function c_interlaced_sobol_point_u64(n, alpha, out, out_len, detail) bind(C, name="rm_qmc_interlaced_sobol_point_u64") result(r)
      import
      integer(c_int32_t) :: r
      integer(c_int64_t), value :: n
      integer(c_int32_t), value :: alpha
      integer(c_int64_t), intent(out), dimension(*) :: out
      integer(c_size_t), value :: out_len
      type(c_ptr), value :: detail
    end function c_interlaced_sobol_point_u64
    function c_interlaced_sobol_point(n, alpha, out, out_len, detail) bind(C, name="rm_qmc_interlaced_sobol_point") result(r)
      import
      integer(c_int32_t) :: r
      integer(c_int64_t), value :: n
      integer(c_int32_t), value :: alpha
      real(c_double), intent(out), dimension(*) :: out
      integer(c_size_t), value :: out_len
      type(c_ptr), value :: detail
    end function c_interlaced_sobol_point
    function c_interlaced_sobol_point_f32(n, alpha, out, out_len, detail) bind(C, name="rm_qmc_interlaced_sobol_point_f32") result(r)
      import
      integer(c_int32_t) :: r
      integer(c_int64_t), value :: n
      integer(c_int32_t), value :: alpha
      real(c_float), intent(out), dimension(*) :: out
      integer(c_size_t), value :: out_len
      type(c_ptr), value :: detail
    end function c_interlaced_sobol_point_f32
    function c_sobol_table_init(dim, out, detail) bind(C, name="rm_qmc_sobol_table_init") result(r)
      import
      integer(c_int32_t) :: r
      integer(c_size_t), value :: dim
      type(qmc_sobol_table), intent(out) :: out
      type(c_ptr), value :: detail
    end function c_sobol_table_init
    function c_sobol_point_u64_with(table, n, out, out_len, detail) bind(C, name="rm_qmc_sobol_point_u64_with") result(r)
      import
      integer(c_int32_t) :: r
      type(qmc_sobol_table), intent(in) :: table
      integer(c_int64_t), value :: n
      integer(c_int64_t), intent(out), dimension(*) :: out
      integer(c_size_t), value :: out_len
      type(c_ptr), value :: detail
    end function c_sobol_point_u64_with
    function c_sobol_point_with(table, n, out, out_len, detail) bind(C, name="rm_qmc_sobol_point_with") result(r)
      import
      integer(c_int32_t) :: r
      type(qmc_sobol_table), intent(in) :: table
      integer(c_int64_t), value :: n
      real(c_double), intent(out), dimension(*) :: out
      integer(c_size_t), value :: out_len
      type(c_ptr), value :: detail
    end function c_sobol_point_with
    function c_sobol_point_with_f32(table, n, out, out_len, detail) bind(C, name="rm_qmc_sobol_point_with_f32") result(r)
      import
      integer(c_int32_t) :: r
      type(qmc_sobol_table), intent(in) :: table
      integer(c_int64_t), value :: n
      real(c_float), intent(out), dimension(*) :: out
      integer(c_size_t), value :: out_len
      type(c_ptr), value :: detail
    end function c_sobol_point_with_f32
    function c_sobol_points_with(table, start, count, out, out_len, detail) bind(C, name="rm_qmc_sobol_points_with") result(r)
      import
      integer(c_int32_t) :: r
      type(qmc_sobol_table), intent(in) :: table
      integer(c_int64_t), value :: start
      integer(c_size_t), value :: count
      real(c_double), intent(out), dimension(*) :: out
      integer(c_size_t), value :: out_len
      type(c_ptr), value :: detail
    end function c_sobol_points_with
    function c_sobol_points_with_f32(table, start, count, out, out_len, detail) bind(C, name="rm_qmc_sobol_points_with_f32") result(r)
      import
      integer(c_int32_t) :: r
      type(qmc_sobol_table), intent(in) :: table
      integer(c_int64_t), value :: start
      integer(c_size_t), value :: count
      real(c_float), intent(out), dimension(*) :: out
      integer(c_size_t), value :: out_len
      type(c_ptr), value :: detail
    end function c_sobol_points_with_f32
    function c_l2_star_discrepancy_squared(points, points_len, dim, out, detail) bind(C, name="rm_qmc_l2_star_discrepancy_squared") result(r)
      import
      integer(c_int32_t) :: r
      real(c_double), intent(in), dimension(*) :: points
      integer(c_size_t), value :: points_len
      integer(c_size_t), value :: dim
      real(c_double), intent(out) :: out
      type(c_ptr), value :: detail
    end function c_l2_star_discrepancy_squared
    function c_l2_star_discrepancy_squared_f32(points, points_len, dim, out, detail) bind(C, name="rm_qmc_l2_star_discrepancy_squared_f32") result(r)
      import
      integer(c_int32_t) :: r
      real(c_float), intent(in), dimension(*) :: points
      integer(c_size_t), value :: points_len
      integer(c_size_t), value :: dim
      real(c_float), intent(out) :: out
      type(c_ptr), value :: detail
    end function c_l2_star_discrepancy_squared_f32
    function c_centered_discrepancy_squared(points, points_len, dim, out, detail) bind(C, name="rm_qmc_centered_discrepancy_squared") result(r)
      import
      integer(c_int32_t) :: r
      real(c_double), intent(in), dimension(*) :: points
      integer(c_size_t), value :: points_len
      integer(c_size_t), value :: dim
      real(c_double), intent(out) :: out
      type(c_ptr), value :: detail
    end function c_centered_discrepancy_squared
    function c_centered_discrepancy_squared_f32(points, points_len, dim, out, detail) bind(C, name="rm_qmc_centered_discrepancy_squared_f32") result(r)
      import
      integer(c_int32_t) :: r
      real(c_float), intent(in), dimension(*) :: points
      integer(c_size_t), value :: points_len
      integer(c_size_t), value :: dim
      real(c_float), intent(out) :: out
      type(c_ptr), value :: detail
    end function c_centered_discrepancy_squared_f32
    function c_wrap_around_discrepancy_squared(points, points_len, dim, out, detail) bind(C, name="rm_qmc_wrap_around_discrepancy_squared") result(r)
      import
      integer(c_int32_t) :: r
      real(c_double), intent(in), dimension(*) :: points
      integer(c_size_t), value :: points_len
      integer(c_size_t), value :: dim
      real(c_double), intent(out) :: out
      type(c_ptr), value :: detail
    end function c_wrap_around_discrepancy_squared
    function c_wrap_around_discrepancy_squared_f32(points, points_len, dim, out, detail) bind(C, name="rm_qmc_wrap_around_discrepancy_squared_f32") result(r)
      import
      integer(c_int32_t) :: r
      real(c_float), intent(in), dimension(*) :: points
      integer(c_size_t), value :: points_len
      integer(c_size_t), value :: dim
      real(c_float), intent(out) :: out
      type(c_ptr), value :: detail
    end function c_wrap_around_discrepancy_squared_f32
    function c_mixture_discrepancy_squared(points, points_len, dim, out, detail) bind(C, name="rm_qmc_mixture_discrepancy_squared") result(r)
      import
      integer(c_int32_t) :: r
      real(c_double), intent(in), dimension(*) :: points
      integer(c_size_t), value :: points_len
      integer(c_size_t), value :: dim
      real(c_double), intent(out) :: out
      type(c_ptr), value :: detail
    end function c_mixture_discrepancy_squared
    function c_mixture_discrepancy_squared_f32(points, points_len, dim, out, detail) bind(C, name="rm_qmc_mixture_discrepancy_squared_f32") result(r)
      import
      integer(c_int32_t) :: r
      real(c_float), intent(in), dimension(*) :: points
      integer(c_size_t), value :: points_len
      integer(c_size_t), value :: dim
      real(c_float), intent(out) :: out
      type(c_ptr), value :: detail
    end function c_mixture_discrepancy_squared_f32
    function c_symmetric_discrepancy_squared(points, points_len, dim, out, detail) bind(C, name="rm_qmc_symmetric_discrepancy_squared") result(r)
      import
      integer(c_int32_t) :: r
      real(c_double), intent(in), dimension(*) :: points
      integer(c_size_t), value :: points_len
      integer(c_size_t), value :: dim
      real(c_double), intent(out) :: out
      type(c_ptr), value :: detail
    end function c_symmetric_discrepancy_squared
    function c_symmetric_discrepancy_squared_f32(points, points_len, dim, out, detail) bind(C, name="rm_qmc_symmetric_discrepancy_squared_f32") result(r)
      import
      integer(c_int32_t) :: r
      real(c_float), intent(in), dimension(*) :: points
      integer(c_size_t), value :: points_len
      integer(c_size_t), value :: dim
      real(c_float), intent(out) :: out
      type(c_ptr), value :: detail
    end function c_symmetric_discrepancy_squared_f32
    function c_unanchored_discrepancy_squared(points, points_len, dim, out, detail) bind(C, name="rm_qmc_unanchored_discrepancy_squared") result(r)
      import
      integer(c_int32_t) :: r
      real(c_double), intent(in), dimension(*) :: points
      integer(c_size_t), value :: points_len
      integer(c_size_t), value :: dim
      real(c_double), intent(out) :: out
      type(c_ptr), value :: detail
    end function c_unanchored_discrepancy_squared
    function c_unanchored_discrepancy_squared_f32(points, points_len, dim, out, detail) bind(C, name="rm_qmc_unanchored_discrepancy_squared_f32") result(r)
      import
      integer(c_int32_t) :: r
      real(c_float), intent(in), dimension(*) :: points
      integer(c_size_t), value :: points_len
      integer(c_size_t), value :: dim
      real(c_float), intent(out) :: out
      type(c_ptr), value :: detail
    end function c_unanchored_discrepancy_squared_f32
    function c_weighted_l2_star_discrepancy_squared(points, points_len, dim, weights, weights_len, out, detail) bind(C, name="rm_qmc_weighted_l2_star_discrepancy_squared") result(r)
      import
      integer(c_int32_t) :: r
      real(c_double), intent(in), dimension(*) :: points
      integer(c_size_t), value :: points_len
      integer(c_size_t), value :: dim
      real(c_double), intent(in), dimension(*) :: weights
      integer(c_size_t), value :: weights_len
      real(c_double), intent(out) :: out
      type(c_ptr), value :: detail
    end function c_weighted_l2_star_discrepancy_squared
    function c_weighted_l2_star_discrepancy_squared_f32(points, points_len, dim, weights, weights_len, out, detail) bind(C, name="rm_qmc_weighted_l2_star_discrepancy_squared_f32") result(r)
      import
      integer(c_int32_t) :: r
      real(c_float), intent(in), dimension(*) :: points
      integer(c_size_t), value :: points_len
      integer(c_size_t), value :: dim
      real(c_float), intent(in), dimension(*) :: weights
      integer(c_size_t), value :: weights_len
      real(c_float), intent(out) :: out
      type(c_ptr), value :: detail
    end function c_weighted_l2_star_discrepancy_squared_f32
    function c_weighted_centered_discrepancy_squared(points, points_len, dim, weights, weights_len, out, detail) bind(C, name="rm_qmc_weighted_centered_discrepancy_squared") result(r)
      import
      integer(c_int32_t) :: r
      real(c_double), intent(in), dimension(*) :: points
      integer(c_size_t), value :: points_len
      integer(c_size_t), value :: dim
      real(c_double), intent(in), dimension(*) :: weights
      integer(c_size_t), value :: weights_len
      real(c_double), intent(out) :: out
      type(c_ptr), value :: detail
    end function c_weighted_centered_discrepancy_squared
    function c_weighted_centered_discrepancy_squared_f32(points, points_len, dim, weights, weights_len, out, detail) bind(C, name="rm_qmc_weighted_centered_discrepancy_squared_f32") result(r)
      import
      integer(c_int32_t) :: r
      real(c_float), intent(in), dimension(*) :: points
      integer(c_size_t), value :: points_len
      integer(c_size_t), value :: dim
      real(c_float), intent(in), dimension(*) :: weights
      integer(c_size_t), value :: weights_len
      real(c_float), intent(out) :: out
      type(c_ptr), value :: detail
    end function c_weighted_centered_discrepancy_squared_f32
    function c_star_discrepancy_1d(points, points_len, work, work_len, out, detail) bind(C, name="rm_qmc_star_discrepancy_1d") result(r)
      import
      integer(c_int32_t) :: r
      real(c_double), intent(in), dimension(*) :: points
      integer(c_size_t), value :: points_len
      real(c_double), intent(out), dimension(*) :: work
      integer(c_size_t), value :: work_len
      real(c_double), intent(out) :: out
      type(c_ptr), value :: detail
    end function c_star_discrepancy_1d
    function c_star_discrepancy_1d_f32(points, points_len, work, work_len, out, detail) bind(C, name="rm_qmc_star_discrepancy_1d_f32") result(r)
      import
      integer(c_int32_t) :: r
      real(c_float), intent(in), dimension(*) :: points
      integer(c_size_t), value :: points_len
      real(c_float), intent(out), dimension(*) :: work
      integer(c_size_t), value :: work_len
      real(c_float), intent(out) :: out
      type(c_ptr), value :: detail
    end function c_star_discrepancy_1d_f32
    function c_star_discrepancy_2d(points, points_len, work, work_len, out, detail) bind(C, name="rm_qmc_star_discrepancy_2d") result(r)
      import
      integer(c_int32_t) :: r
      real(c_double), intent(in), dimension(*) :: points
      integer(c_size_t), value :: points_len
      real(c_double), intent(out), dimension(*) :: work
      integer(c_size_t), value :: work_len
      real(c_double), intent(out) :: out
      type(c_ptr), value :: detail
    end function c_star_discrepancy_2d
    function c_star_discrepancy_2d_f32(points, points_len, work, work_len, out, detail) bind(C, name="rm_qmc_star_discrepancy_2d_f32") result(r)
      import
      integer(c_int32_t) :: r
      real(c_float), intent(in), dimension(*) :: points
      integer(c_size_t), value :: points_len
      real(c_float), intent(out), dimension(*) :: work
      integer(c_size_t), value :: work_len
      real(c_float), intent(out) :: out
      type(c_ptr), value :: detail
    end function c_star_discrepancy_2d_f32
  end interface
  public :: qmc_error_kind, qmc_error_kind_name, qmc_version
  public :: qmc_radical_inverse
  public :: qmc_radical_inverse_f32
  public :: qmc_van_der_corput
  public :: qmc_van_der_corput_f32
  public :: qmc_unit_from_u64
  public :: qmc_unit_from_u64_f32
  public :: qmc_radical_inverse_exact
  public :: qmc_nth_prime
  public :: qmc_halton_point
  public :: qmc_halton_point_f32
  public :: qmc_mix64
  public :: qmc_dimension_seed
  public :: qmc_owen_van_der_corput
  public :: qmc_owen_van_der_corput_f32
  public :: qmc_owen_scramble_u64
  public :: qmc_scrambled_radical_inverse
  public :: qmc_scrambled_radical_inverse_f32
  public :: qmc_scrambled_halton_point
  public :: qmc_scrambled_halton_point_f32
  public :: qmc_leaped_halton_point
  public :: qmc_leaped_halton_point_f32
  public :: qmc_permuted_radical_inverse
  public :: qmc_permuted_radical_inverse_f32
  public :: qmc_permuted_halton_point
  public :: qmc_permuted_halton_point_f32
  public :: qmc_owen_sobol_point
  public :: qmc_owen_sobol_point_f32
  public :: qmc_digital_shift_sobol_point
  public :: qmc_digital_shift_sobol_point_f32
  public :: qmc_lms_sobol_point_u64
  public :: qmc_lms_sobol_point
  public :: qmc_lms_sobol_point_f32
  public :: qmc_hammersley_point
  public :: qmc_hammersley_point_f32
  public :: qmc_halton_points
  public :: qmc_halton_points_f32
  public :: qmc_korobov_generator
  public :: qmc_lattice_point
  public :: qmc_lattice_point_f32
  public :: qmc_shifted_lattice_point
  public :: qmc_shifted_lattice_point_f32
  public :: qmc_cbc_generator
  public :: qmc_cbc_generator_f32
  public :: qmc_lattice_criterion
  public :: qmc_lattice_criterion_f32
  public :: qmc_embedded_lattice_point
  public :: qmc_embedded_lattice_point_f32
  public :: qmc_embedded_lattice_point_u64
  public :: qmc_sobol_point
  public :: qmc_sobol_point_f32
  public :: qmc_sobol_point_u64
  public :: qmc_interlaced_sobol_point_u64
  public :: qmc_interlaced_sobol_point
  public :: qmc_interlaced_sobol_point_f32
  public :: qmc_sobol_table_init
  public :: qmc_sobol_point_u64_with
  public :: qmc_sobol_point_with
  public :: qmc_sobol_point_with_f32
  public :: qmc_sobol_points_with
  public :: qmc_sobol_points_with_f32
  public :: qmc_l2_star_discrepancy_squared
  public :: qmc_l2_star_discrepancy_squared_f32
  public :: qmc_centered_discrepancy_squared
  public :: qmc_centered_discrepancy_squared_f32
  public :: qmc_wrap_around_discrepancy_squared
  public :: qmc_wrap_around_discrepancy_squared_f32
  public :: qmc_mixture_discrepancy_squared
  public :: qmc_mixture_discrepancy_squared_f32
  public :: qmc_symmetric_discrepancy_squared
  public :: qmc_symmetric_discrepancy_squared_f32
  public :: qmc_unanchored_discrepancy_squared
  public :: qmc_unanchored_discrepancy_squared_f32
  public :: qmc_weighted_l2_star_discrepancy_squared
  public :: qmc_weighted_l2_star_discrepancy_squared_f32
  public :: qmc_weighted_centered_discrepancy_squared
  public :: qmc_weighted_centered_discrepancy_squared_f32
  public :: qmc_star_discrepancy_1d
  public :: qmc_star_discrepancy_1d_f32
  public :: qmc_star_discrepancy_2d
  public :: qmc_star_discrepancy_2d_f32
contains
  function cstr(p) result(s)
    type(c_ptr), intent(in) :: p
    character(len=:), allocatable :: s
    character(kind=c_char), pointer :: a(:)
    integer :: i, n
    if (.not. c_associated(p)) then
      s = ""
      return
    end if
    n = int(c_strlen(p))
    call c_f_pointer(p, a, [n])
    allocate(character(len=n) :: s)
    do i = 1, n
      s(i:i) = a(i)
    end do
  end function cstr

  function qmc_error_kind(code) result(kind)
    integer(c_int32_t), intent(in) :: code
    integer(c_int32_t) :: kind
    kind = c_error_kind(code)
  end function qmc_error_kind

  function qmc_error_kind_name(code) result(name)
    integer(c_int32_t), intent(in) :: code
    character(len=:), allocatable :: name
    name = cstr(c_error_kind_name(code))
  end function qmc_error_kind_name

  function qmc_version() result(v)
    character(len=:), allocatable :: v
    v = cstr(c_version())
  end function qmc_version

  function qmc_radical_inverse(n, base, out) result(status)
    integer(c_int32_t) :: status
    integer(c_int64_t), intent(in) :: n
    integer(c_int32_t), intent(in) :: base
    real(c_double), intent(out) :: out
    status = c_radical_inverse(n, base, out, c_null_ptr)
  end function qmc_radical_inverse

  function qmc_radical_inverse_f32(n, base, out) result(status)
    integer(c_int32_t) :: status
    integer(c_int64_t), intent(in) :: n
    integer(c_int32_t), intent(in) :: base
    real(c_float), intent(out) :: out
    status = c_radical_inverse_f32(n, base, out, c_null_ptr)
  end function qmc_radical_inverse_f32

  function qmc_van_der_corput(n, out) result(status)
    integer(c_int32_t) :: status
    integer(c_int64_t), intent(in) :: n
    real(c_double), intent(out) :: out
    status = c_van_der_corput(n, out, c_null_ptr)
  end function qmc_van_der_corput

  function qmc_van_der_corput_f32(n, out) result(status)
    integer(c_int32_t) :: status
    integer(c_int64_t), intent(in) :: n
    real(c_float), intent(out) :: out
    status = c_van_der_corput_f32(n, out, c_null_ptr)
  end function qmc_van_der_corput_f32

  function qmc_unit_from_u64(x, out) result(status)
    integer(c_int32_t) :: status
    integer(c_int64_t), intent(in) :: x
    real(c_double), intent(out) :: out
    status = c_unit_from_u64(x, out, c_null_ptr)
  end function qmc_unit_from_u64

  function qmc_unit_from_u64_f32(x, out) result(status)
    integer(c_int32_t) :: status
    integer(c_int64_t), intent(in) :: x
    real(c_float), intent(out) :: out
    status = c_unit_from_u64_f32(x, out, c_null_ptr)
  end function qmc_unit_from_u64_f32

  function qmc_radical_inverse_exact(n, base, out) result(status)
    integer(c_int32_t) :: status
    integer(c_int64_t), intent(in) :: n
    integer(c_int32_t), intent(in) :: base
    type(qmc_fraction), intent(out) :: out
    status = c_radical_inverse_exact(n, base, out, c_null_ptr)
  end function qmc_radical_inverse_exact

  function qmc_nth_prime(j, out) result(status)
    integer(c_int32_t) :: status
    integer(c_size_t), intent(in) :: j
    integer(c_int32_t), intent(out) :: out
    status = c_nth_prime(j, out, c_null_ptr)
  end function qmc_nth_prime

  function qmc_halton_point(n, out) result(status)
    integer(c_int32_t) :: status
    integer(c_int64_t), intent(in) :: n
    real(c_double), intent(out), contiguous :: out(:)
    status = c_halton_point(n, out, int(size(out), c_size_t), c_null_ptr)
  end function qmc_halton_point

  function qmc_halton_point_f32(n, out) result(status)
    integer(c_int32_t) :: status
    integer(c_int64_t), intent(in) :: n
    real(c_float), intent(out), contiguous :: out(:)
    status = c_halton_point_f32(n, out, int(size(out), c_size_t), c_null_ptr)
  end function qmc_halton_point_f32

  function qmc_mix64(x, out) result(status)
    integer(c_int32_t) :: status
    integer(c_int64_t), intent(in) :: x
    integer(c_int64_t), intent(out) :: out
    status = c_mix64(x, out, c_null_ptr)
  end function qmc_mix64

  function qmc_dimension_seed(seed, j, out) result(status)
    integer(c_int32_t) :: status
    integer(c_int64_t), intent(in) :: seed
    integer(c_size_t), intent(in) :: j
    integer(c_int64_t), intent(out) :: out
    status = c_dimension_seed(seed, j, out, c_null_ptr)
  end function qmc_dimension_seed

  function qmc_owen_van_der_corput(n, seed, out) result(status)
    integer(c_int32_t) :: status
    integer(c_int64_t), intent(in) :: n
    integer(c_int64_t), intent(in) :: seed
    real(c_double), intent(out) :: out
    status = c_owen_van_der_corput(n, seed, out, c_null_ptr)
  end function qmc_owen_van_der_corput

  function qmc_owen_van_der_corput_f32(n, seed, out) result(status)
    integer(c_int32_t) :: status
    integer(c_int64_t), intent(in) :: n
    integer(c_int64_t), intent(in) :: seed
    real(c_float), intent(out) :: out
    status = c_owen_van_der_corput_f32(n, seed, out, c_null_ptr)
  end function qmc_owen_van_der_corput_f32

  function qmc_owen_scramble_u64(x, seed, out) result(status)
    integer(c_int32_t) :: status
    integer(c_int64_t), intent(in) :: x
    integer(c_int64_t), intent(in) :: seed
    integer(c_int64_t), intent(out) :: out
    status = c_owen_scramble_u64(x, seed, out, c_null_ptr)
  end function qmc_owen_scramble_u64

  function qmc_scrambled_radical_inverse(n, base, seed, out) result(status)
    integer(c_int32_t) :: status
    integer(c_int64_t), intent(in) :: n
    integer(c_int32_t), intent(in) :: base
    integer(c_int64_t), intent(in) :: seed
    real(c_double), intent(out) :: out
    status = c_scrambled_radical_inverse(n, base, seed, out, c_null_ptr)
  end function qmc_scrambled_radical_inverse

  function qmc_scrambled_radical_inverse_f32(n, base, seed, out) result(status)
    integer(c_int32_t) :: status
    integer(c_int64_t), intent(in) :: n
    integer(c_int32_t), intent(in) :: base
    integer(c_int64_t), intent(in) :: seed
    real(c_float), intent(out) :: out
    status = c_scrambled_radical_inverse_f32(n, base, seed, out, c_null_ptr)
  end function qmc_scrambled_radical_inverse_f32

  function qmc_scrambled_halton_point(n, seed, out) result(status)
    integer(c_int32_t) :: status
    integer(c_int64_t), intent(in) :: n
    integer(c_int64_t), intent(in) :: seed
    real(c_double), intent(out), contiguous :: out(:)
    status = c_scrambled_halton_point(n, seed, out, int(size(out), c_size_t), c_null_ptr)
  end function qmc_scrambled_halton_point

  function qmc_scrambled_halton_point_f32(n, seed, out) result(status)
    integer(c_int32_t) :: status
    integer(c_int64_t), intent(in) :: n
    integer(c_int64_t), intent(in) :: seed
    real(c_float), intent(out), contiguous :: out(:)
    status = c_scrambled_halton_point_f32(n, seed, out, int(size(out), c_size_t), c_null_ptr)
  end function qmc_scrambled_halton_point_f32

  function qmc_leaped_halton_point(n, leap, out) result(status)
    integer(c_int32_t) :: status
    integer(c_int64_t), intent(in) :: n
    integer(c_int64_t), intent(in) :: leap
    real(c_double), intent(out), contiguous :: out(:)
    status = c_leaped_halton_point(n, leap, out, int(size(out), c_size_t), c_null_ptr)
  end function qmc_leaped_halton_point

  function qmc_leaped_halton_point_f32(n, leap, out) result(status)
    integer(c_int32_t) :: status
    integer(c_int64_t), intent(in) :: n
    integer(c_int64_t), intent(in) :: leap
    real(c_float), intent(out), contiguous :: out(:)
    status = c_leaped_halton_point_f32(n, leap, out, int(size(out), c_size_t), c_null_ptr)
  end function qmc_leaped_halton_point_f32

  function qmc_permuted_radical_inverse(n, base, seed, out) result(status)
    integer(c_int32_t) :: status
    integer(c_int64_t), intent(in) :: n
    integer(c_int32_t), intent(in) :: base
    integer(c_int64_t), intent(in) :: seed
    real(c_double), intent(out) :: out
    status = c_permuted_radical_inverse(n, base, seed, out, c_null_ptr)
  end function qmc_permuted_radical_inverse

  function qmc_permuted_radical_inverse_f32(n, base, seed, out) result(status)
    integer(c_int32_t) :: status
    integer(c_int64_t), intent(in) :: n
    integer(c_int32_t), intent(in) :: base
    integer(c_int64_t), intent(in) :: seed
    real(c_float), intent(out) :: out
    status = c_permuted_radical_inverse_f32(n, base, seed, out, c_null_ptr)
  end function qmc_permuted_radical_inverse_f32

  function qmc_permuted_halton_point(n, seed, out) result(status)
    integer(c_int32_t) :: status
    integer(c_int64_t), intent(in) :: n
    integer(c_int64_t), intent(in) :: seed
    real(c_double), intent(out), contiguous :: out(:)
    status = c_permuted_halton_point(n, seed, out, int(size(out), c_size_t), c_null_ptr)
  end function qmc_permuted_halton_point

  function qmc_permuted_halton_point_f32(n, seed, out) result(status)
    integer(c_int32_t) :: status
    integer(c_int64_t), intent(in) :: n
    integer(c_int64_t), intent(in) :: seed
    real(c_float), intent(out), contiguous :: out(:)
    status = c_permuted_halton_point_f32(n, seed, out, int(size(out), c_size_t), c_null_ptr)
  end function qmc_permuted_halton_point_f32

  function qmc_owen_sobol_point(n, seed, out) result(status)
    integer(c_int32_t) :: status
    integer(c_int64_t), intent(in) :: n
    integer(c_int64_t), intent(in) :: seed
    real(c_double), intent(out), contiguous :: out(:)
    status = c_owen_sobol_point(n, seed, out, int(size(out), c_size_t), c_null_ptr)
  end function qmc_owen_sobol_point

  function qmc_owen_sobol_point_f32(n, seed, out) result(status)
    integer(c_int32_t) :: status
    integer(c_int64_t), intent(in) :: n
    integer(c_int64_t), intent(in) :: seed
    real(c_float), intent(out), contiguous :: out(:)
    status = c_owen_sobol_point_f32(n, seed, out, int(size(out), c_size_t), c_null_ptr)
  end function qmc_owen_sobol_point_f32

  function qmc_digital_shift_sobol_point(n, seed, out) result(status)
    integer(c_int32_t) :: status
    integer(c_int64_t), intent(in) :: n
    integer(c_int64_t), intent(in) :: seed
    real(c_double), intent(out), contiguous :: out(:)
    status = c_digital_shift_sobol_point(n, seed, out, int(size(out), c_size_t), c_null_ptr)
  end function qmc_digital_shift_sobol_point

  function qmc_digital_shift_sobol_point_f32(n, seed, out) result(status)
    integer(c_int32_t) :: status
    integer(c_int64_t), intent(in) :: n
    integer(c_int64_t), intent(in) :: seed
    real(c_float), intent(out), contiguous :: out(:)
    status = c_digital_shift_sobol_point_f32(n, seed, out, int(size(out), c_size_t), c_null_ptr)
  end function qmc_digital_shift_sobol_point_f32

  function qmc_lms_sobol_point_u64(n, seed, out) result(status)
    integer(c_int32_t) :: status
    integer(c_int64_t), intent(in) :: n
    integer(c_int64_t), intent(in) :: seed
    integer(c_int64_t), intent(out), contiguous :: out(:)
    status = c_lms_sobol_point_u64(n, seed, out, int(size(out), c_size_t), c_null_ptr)
  end function qmc_lms_sobol_point_u64

  function qmc_lms_sobol_point(n, seed, out) result(status)
    integer(c_int32_t) :: status
    integer(c_int64_t), intent(in) :: n
    integer(c_int64_t), intent(in) :: seed
    real(c_double), intent(out), contiguous :: out(:)
    status = c_lms_sobol_point(n, seed, out, int(size(out), c_size_t), c_null_ptr)
  end function qmc_lms_sobol_point

  function qmc_lms_sobol_point_f32(n, seed, out) result(status)
    integer(c_int32_t) :: status
    integer(c_int64_t), intent(in) :: n
    integer(c_int64_t), intent(in) :: seed
    real(c_float), intent(out), contiguous :: out(:)
    status = c_lms_sobol_point_f32(n, seed, out, int(size(out), c_size_t), c_null_ptr)
  end function qmc_lms_sobol_point_f32

  function qmc_hammersley_point(i, n_points, out) result(status)
    integer(c_int32_t) :: status
    integer(c_int64_t), intent(in) :: i
    integer(c_int64_t), intent(in) :: n_points
    real(c_double), intent(out), contiguous :: out(:)
    status = c_hammersley_point(i, n_points, out, int(size(out), c_size_t), c_null_ptr)
  end function qmc_hammersley_point

  function qmc_hammersley_point_f32(i, n_points, out) result(status)
    integer(c_int32_t) :: status
    integer(c_int64_t), intent(in) :: i
    integer(c_int64_t), intent(in) :: n_points
    real(c_float), intent(out), contiguous :: out(:)
    status = c_hammersley_point_f32(i, n_points, out, int(size(out), c_size_t), c_null_ptr)
  end function qmc_hammersley_point_f32

  function qmc_halton_points(start, dim, out) result(status)
    integer(c_int32_t) :: status
    integer(c_int64_t), intent(in) :: start
    integer(c_size_t), intent(in) :: dim
    real(c_double), intent(out), contiguous :: out(:)
    status = c_halton_points(start, dim, out, int(size(out), c_size_t), c_null_ptr)
  end function qmc_halton_points

  function qmc_halton_points_f32(start, dim, out) result(status)
    integer(c_int32_t) :: status
    integer(c_int64_t), intent(in) :: start
    integer(c_size_t), intent(in) :: dim
    real(c_float), intent(out), contiguous :: out(:)
    status = c_halton_points_f32(start, dim, out, int(size(out), c_size_t), c_null_ptr)
  end function qmc_halton_points_f32

  function qmc_korobov_generator(a, n_points, out) result(status)
    integer(c_int32_t) :: status
    integer(c_int64_t), intent(in) :: a
    integer(c_int64_t), intent(in) :: n_points
    integer(c_int64_t), intent(out), contiguous :: out(:)
    status = c_korobov_generator(a, n_points, out, int(size(out), c_size_t), c_null_ptr)
  end function qmc_korobov_generator

  function qmc_lattice_point(n, n_points, generator, out) result(status)
    integer(c_int32_t) :: status
    integer(c_int64_t), intent(in) :: n
    integer(c_int64_t), intent(in) :: n_points
    integer(c_int64_t), intent(in), contiguous :: generator(:)
    real(c_double), intent(out), contiguous :: out(:)
    status = c_lattice_point(n, n_points, generator, int(size(generator), c_size_t), out, int(size(out), c_size_t), c_null_ptr)
  end function qmc_lattice_point

  function qmc_lattice_point_f32(n, n_points, generator, out) result(status)
    integer(c_int32_t) :: status
    integer(c_int64_t), intent(in) :: n
    integer(c_int64_t), intent(in) :: n_points
    integer(c_int64_t), intent(in), contiguous :: generator(:)
    real(c_float), intent(out), contiguous :: out(:)
    status = c_lattice_point_f32(n, n_points, generator, int(size(generator), c_size_t), out, int(size(out), c_size_t), c_null_ptr)
  end function qmc_lattice_point_f32

  function qmc_shifted_lattice_point(n, n_points, generator, shift, out) result(status)
    integer(c_int32_t) :: status
    integer(c_int64_t), intent(in) :: n
    integer(c_int64_t), intent(in) :: n_points
    integer(c_int64_t), intent(in), contiguous :: generator(:)
    real(c_double), intent(in), contiguous :: shift(:)
    real(c_double), intent(out), contiguous :: out(:)
    status = c_shifted_lattice_point(n, n_points, generator, int(size(generator), c_size_t), shift, int(size(shift), c_size_t), out, int(size(out), c_size_t), c_null_ptr)
  end function qmc_shifted_lattice_point

  function qmc_shifted_lattice_point_f32(n, n_points, generator, shift, out) result(status)
    integer(c_int32_t) :: status
    integer(c_int64_t), intent(in) :: n
    integer(c_int64_t), intent(in) :: n_points
    integer(c_int64_t), intent(in), contiguous :: generator(:)
    real(c_float), intent(in), contiguous :: shift(:)
    real(c_float), intent(out), contiguous :: out(:)
    status = c_shifted_lattice_point_f32(n, n_points, generator, int(size(generator), c_size_t), shift, int(size(shift), c_size_t), out, int(size(out), c_size_t), c_null_ptr)
  end function qmc_shifted_lattice_point_f32

  function qmc_cbc_generator(n_points, weights, out, work, criterion) result(status)
    integer(c_int32_t) :: status
    integer(c_int64_t), intent(in) :: n_points
    real(c_double), intent(in), contiguous :: weights(:)
    integer(c_int64_t), intent(out), contiguous :: out(:)
    real(c_double), intent(out), contiguous :: work(:)
    real(c_double), intent(out) :: criterion
    status = c_cbc_generator(n_points, weights, int(size(weights), c_size_t), out, int(size(out), c_size_t), work, int(size(work), c_size_t), criterion, c_null_ptr)
  end function qmc_cbc_generator

  function qmc_cbc_generator_f32(n_points, weights, out, work, criterion) result(status)
    integer(c_int32_t) :: status
    integer(c_int64_t), intent(in) :: n_points
    real(c_float), intent(in), contiguous :: weights(:)
    integer(c_int64_t), intent(out), contiguous :: out(:)
    real(c_float), intent(out), contiguous :: work(:)
    real(c_float), intent(out) :: criterion
    status = c_cbc_generator_f32(n_points, weights, int(size(weights), c_size_t), out, int(size(out), c_size_t), work, int(size(work), c_size_t), criterion, c_null_ptr)
  end function qmc_cbc_generator_f32

  function qmc_lattice_criterion(n_points, generator, weights, out) result(status)
    integer(c_int32_t) :: status
    integer(c_int64_t), intent(in) :: n_points
    integer(c_int64_t), intent(in), contiguous :: generator(:)
    real(c_double), intent(in), contiguous :: weights(:)
    real(c_double), intent(out) :: out
    status = c_lattice_criterion(n_points, generator, int(size(generator), c_size_t), weights, int(size(weights), c_size_t), out, c_null_ptr)
  end function qmc_lattice_criterion

  function qmc_lattice_criterion_f32(n_points, generator, weights, out) result(status)
    integer(c_int32_t) :: status
    integer(c_int64_t), intent(in) :: n_points
    integer(c_int64_t), intent(in), contiguous :: generator(:)
    real(c_float), intent(in), contiguous :: weights(:)
    real(c_float), intent(out) :: out
    status = c_lattice_criterion_f32(n_points, generator, int(size(generator), c_size_t), weights, int(size(weights), c_size_t), out, c_null_ptr)
  end function qmc_lattice_criterion_f32

  function qmc_embedded_lattice_point(i, m_max, generator, out) result(status)
    integer(c_int32_t) :: status
    integer(c_int64_t), intent(in) :: i
    integer(c_int32_t), intent(in) :: m_max
    integer(c_int64_t), intent(in), contiguous :: generator(:)
    real(c_double), intent(out), contiguous :: out(:)
    status = c_embedded_lattice_point(i, m_max, generator, int(size(generator), c_size_t), out, int(size(out), c_size_t), c_null_ptr)
  end function qmc_embedded_lattice_point

  function qmc_embedded_lattice_point_f32(i, m_max, generator, out) result(status)
    integer(c_int32_t) :: status
    integer(c_int64_t), intent(in) :: i
    integer(c_int32_t), intent(in) :: m_max
    integer(c_int64_t), intent(in), contiguous :: generator(:)
    real(c_float), intent(out), contiguous :: out(:)
    status = c_embedded_lattice_point_f32(i, m_max, generator, int(size(generator), c_size_t), out, int(size(out), c_size_t), c_null_ptr)
  end function qmc_embedded_lattice_point_f32

  function qmc_embedded_lattice_point_u64(i, m_max, generator, out) result(status)
    integer(c_int32_t) :: status
    integer(c_int64_t), intent(in) :: i
    integer(c_int32_t), intent(in) :: m_max
    integer(c_int64_t), intent(in), contiguous :: generator(:)
    integer(c_int64_t), intent(out), contiguous :: out(:)
    status = c_embedded_lattice_point_u64(i, m_max, generator, int(size(generator), c_size_t), out, int(size(out), c_size_t), c_null_ptr)
  end function qmc_embedded_lattice_point_u64

  function qmc_sobol_point(n, out) result(status)
    integer(c_int32_t) :: status
    integer(c_int64_t), intent(in) :: n
    real(c_double), intent(out), contiguous :: out(:)
    status = c_sobol_point(n, out, int(size(out), c_size_t), c_null_ptr)
  end function qmc_sobol_point

  function qmc_sobol_point_f32(n, out) result(status)
    integer(c_int32_t) :: status
    integer(c_int64_t), intent(in) :: n
    real(c_float), intent(out), contiguous :: out(:)
    status = c_sobol_point_f32(n, out, int(size(out), c_size_t), c_null_ptr)
  end function qmc_sobol_point_f32

  function qmc_sobol_point_u64(n, out) result(status)
    integer(c_int32_t) :: status
    integer(c_int64_t), intent(in) :: n
    integer(c_int64_t), intent(out), contiguous :: out(:)
    status = c_sobol_point_u64(n, out, int(size(out), c_size_t), c_null_ptr)
  end function qmc_sobol_point_u64

  function qmc_interlaced_sobol_point_u64(n, alpha, out) result(status)
    integer(c_int32_t) :: status
    integer(c_int64_t), intent(in) :: n
    integer(c_int32_t), intent(in) :: alpha
    integer(c_int64_t), intent(out), contiguous :: out(:)
    status = c_interlaced_sobol_point_u64(n, alpha, out, int(size(out), c_size_t), c_null_ptr)
  end function qmc_interlaced_sobol_point_u64

  function qmc_interlaced_sobol_point(n, alpha, out) result(status)
    integer(c_int32_t) :: status
    integer(c_int64_t), intent(in) :: n
    integer(c_int32_t), intent(in) :: alpha
    real(c_double), intent(out), contiguous :: out(:)
    status = c_interlaced_sobol_point(n, alpha, out, int(size(out), c_size_t), c_null_ptr)
  end function qmc_interlaced_sobol_point

  function qmc_interlaced_sobol_point_f32(n, alpha, out) result(status)
    integer(c_int32_t) :: status
    integer(c_int64_t), intent(in) :: n
    integer(c_int32_t), intent(in) :: alpha
    real(c_float), intent(out), contiguous :: out(:)
    status = c_interlaced_sobol_point_f32(n, alpha, out, int(size(out), c_size_t), c_null_ptr)
  end function qmc_interlaced_sobol_point_f32

  function qmc_sobol_table_init(dim, out) result(status)
    integer(c_int32_t) :: status
    integer(c_size_t), intent(in) :: dim
    type(qmc_sobol_table), intent(out) :: out
    status = c_sobol_table_init(dim, out, c_null_ptr)
  end function qmc_sobol_table_init

  function qmc_sobol_point_u64_with(table, n, out) result(status)
    integer(c_int32_t) :: status
    type(qmc_sobol_table), intent(in) :: table
    integer(c_int64_t), intent(in) :: n
    integer(c_int64_t), intent(out), contiguous :: out(:)
    status = c_sobol_point_u64_with(table, n, out, int(size(out), c_size_t), c_null_ptr)
  end function qmc_sobol_point_u64_with

  function qmc_sobol_point_with(table, n, out) result(status)
    integer(c_int32_t) :: status
    type(qmc_sobol_table), intent(in) :: table
    integer(c_int64_t), intent(in) :: n
    real(c_double), intent(out), contiguous :: out(:)
    status = c_sobol_point_with(table, n, out, int(size(out), c_size_t), c_null_ptr)
  end function qmc_sobol_point_with

  function qmc_sobol_point_with_f32(table, n, out) result(status)
    integer(c_int32_t) :: status
    type(qmc_sobol_table), intent(in) :: table
    integer(c_int64_t), intent(in) :: n
    real(c_float), intent(out), contiguous :: out(:)
    status = c_sobol_point_with_f32(table, n, out, int(size(out), c_size_t), c_null_ptr)
  end function qmc_sobol_point_with_f32

  function qmc_sobol_points_with(table, start, count, out) result(status)
    integer(c_int32_t) :: status
    type(qmc_sobol_table), intent(in) :: table
    integer(c_int64_t), intent(in) :: start
    integer(c_size_t), intent(in) :: count
    real(c_double), intent(out), contiguous :: out(:)
    status = c_sobol_points_with(table, start, count, out, int(size(out), c_size_t), c_null_ptr)
  end function qmc_sobol_points_with

  function qmc_sobol_points_with_f32(table, start, count, out) result(status)
    integer(c_int32_t) :: status
    type(qmc_sobol_table), intent(in) :: table
    integer(c_int64_t), intent(in) :: start
    integer(c_size_t), intent(in) :: count
    real(c_float), intent(out), contiguous :: out(:)
    status = c_sobol_points_with_f32(table, start, count, out, int(size(out), c_size_t), c_null_ptr)
  end function qmc_sobol_points_with_f32

  function qmc_l2_star_discrepancy_squared(points, dim, out) result(status)
    integer(c_int32_t) :: status
    real(c_double), intent(in), contiguous :: points(:)
    integer(c_size_t), intent(in) :: dim
    real(c_double), intent(out) :: out
    status = c_l2_star_discrepancy_squared(points, int(size(points), c_size_t), dim, out, c_null_ptr)
  end function qmc_l2_star_discrepancy_squared

  function qmc_l2_star_discrepancy_squared_f32(points, dim, out) result(status)
    integer(c_int32_t) :: status
    real(c_float), intent(in), contiguous :: points(:)
    integer(c_size_t), intent(in) :: dim
    real(c_float), intent(out) :: out
    status = c_l2_star_discrepancy_squared_f32(points, int(size(points), c_size_t), dim, out, c_null_ptr)
  end function qmc_l2_star_discrepancy_squared_f32

  function qmc_centered_discrepancy_squared(points, dim, out) result(status)
    integer(c_int32_t) :: status
    real(c_double), intent(in), contiguous :: points(:)
    integer(c_size_t), intent(in) :: dim
    real(c_double), intent(out) :: out
    status = c_centered_discrepancy_squared(points, int(size(points), c_size_t), dim, out, c_null_ptr)
  end function qmc_centered_discrepancy_squared

  function qmc_centered_discrepancy_squared_f32(points, dim, out) result(status)
    integer(c_int32_t) :: status
    real(c_float), intent(in), contiguous :: points(:)
    integer(c_size_t), intent(in) :: dim
    real(c_float), intent(out) :: out
    status = c_centered_discrepancy_squared_f32(points, int(size(points), c_size_t), dim, out, c_null_ptr)
  end function qmc_centered_discrepancy_squared_f32

  function qmc_wrap_around_discrepancy_squared(points, dim, out) result(status)
    integer(c_int32_t) :: status
    real(c_double), intent(in), contiguous :: points(:)
    integer(c_size_t), intent(in) :: dim
    real(c_double), intent(out) :: out
    status = c_wrap_around_discrepancy_squared(points, int(size(points), c_size_t), dim, out, c_null_ptr)
  end function qmc_wrap_around_discrepancy_squared

  function qmc_wrap_around_discrepancy_squared_f32(points, dim, out) result(status)
    integer(c_int32_t) :: status
    real(c_float), intent(in), contiguous :: points(:)
    integer(c_size_t), intent(in) :: dim
    real(c_float), intent(out) :: out
    status = c_wrap_around_discrepancy_squared_f32(points, int(size(points), c_size_t), dim, out, c_null_ptr)
  end function qmc_wrap_around_discrepancy_squared_f32

  function qmc_mixture_discrepancy_squared(points, dim, out) result(status)
    integer(c_int32_t) :: status
    real(c_double), intent(in), contiguous :: points(:)
    integer(c_size_t), intent(in) :: dim
    real(c_double), intent(out) :: out
    status = c_mixture_discrepancy_squared(points, int(size(points), c_size_t), dim, out, c_null_ptr)
  end function qmc_mixture_discrepancy_squared

  function qmc_mixture_discrepancy_squared_f32(points, dim, out) result(status)
    integer(c_int32_t) :: status
    real(c_float), intent(in), contiguous :: points(:)
    integer(c_size_t), intent(in) :: dim
    real(c_float), intent(out) :: out
    status = c_mixture_discrepancy_squared_f32(points, int(size(points), c_size_t), dim, out, c_null_ptr)
  end function qmc_mixture_discrepancy_squared_f32

  function qmc_symmetric_discrepancy_squared(points, dim, out) result(status)
    integer(c_int32_t) :: status
    real(c_double), intent(in), contiguous :: points(:)
    integer(c_size_t), intent(in) :: dim
    real(c_double), intent(out) :: out
    status = c_symmetric_discrepancy_squared(points, int(size(points), c_size_t), dim, out, c_null_ptr)
  end function qmc_symmetric_discrepancy_squared

  function qmc_symmetric_discrepancy_squared_f32(points, dim, out) result(status)
    integer(c_int32_t) :: status
    real(c_float), intent(in), contiguous :: points(:)
    integer(c_size_t), intent(in) :: dim
    real(c_float), intent(out) :: out
    status = c_symmetric_discrepancy_squared_f32(points, int(size(points), c_size_t), dim, out, c_null_ptr)
  end function qmc_symmetric_discrepancy_squared_f32

  function qmc_unanchored_discrepancy_squared(points, dim, out) result(status)
    integer(c_int32_t) :: status
    real(c_double), intent(in), contiguous :: points(:)
    integer(c_size_t), intent(in) :: dim
    real(c_double), intent(out) :: out
    status = c_unanchored_discrepancy_squared(points, int(size(points), c_size_t), dim, out, c_null_ptr)
  end function qmc_unanchored_discrepancy_squared

  function qmc_unanchored_discrepancy_squared_f32(points, dim, out) result(status)
    integer(c_int32_t) :: status
    real(c_float), intent(in), contiguous :: points(:)
    integer(c_size_t), intent(in) :: dim
    real(c_float), intent(out) :: out
    status = c_unanchored_discrepancy_squared_f32(points, int(size(points), c_size_t), dim, out, c_null_ptr)
  end function qmc_unanchored_discrepancy_squared_f32

  function qmc_weighted_l2_star_discrepancy_squared(points, dim, weights, out) result(status)
    integer(c_int32_t) :: status
    real(c_double), intent(in), contiguous :: points(:)
    integer(c_size_t), intent(in) :: dim
    real(c_double), intent(in), contiguous :: weights(:)
    real(c_double), intent(out) :: out
    status = c_weighted_l2_star_discrepancy_squared(points, int(size(points), c_size_t), dim, weights, int(size(weights), c_size_t), out, c_null_ptr)
  end function qmc_weighted_l2_star_discrepancy_squared

  function qmc_weighted_l2_star_discrepancy_squared_f32(points, dim, weights, out) result(status)
    integer(c_int32_t) :: status
    real(c_float), intent(in), contiguous :: points(:)
    integer(c_size_t), intent(in) :: dim
    real(c_float), intent(in), contiguous :: weights(:)
    real(c_float), intent(out) :: out
    status = c_weighted_l2_star_discrepancy_squared_f32(points, int(size(points), c_size_t), dim, weights, int(size(weights), c_size_t), out, c_null_ptr)
  end function qmc_weighted_l2_star_discrepancy_squared_f32

  function qmc_weighted_centered_discrepancy_squared(points, dim, weights, out) result(status)
    integer(c_int32_t) :: status
    real(c_double), intent(in), contiguous :: points(:)
    integer(c_size_t), intent(in) :: dim
    real(c_double), intent(in), contiguous :: weights(:)
    real(c_double), intent(out) :: out
    status = c_weighted_centered_discrepancy_squared(points, int(size(points), c_size_t), dim, weights, int(size(weights), c_size_t), out, c_null_ptr)
  end function qmc_weighted_centered_discrepancy_squared

  function qmc_weighted_centered_discrepancy_squared_f32(points, dim, weights, out) result(status)
    integer(c_int32_t) :: status
    real(c_float), intent(in), contiguous :: points(:)
    integer(c_size_t), intent(in) :: dim
    real(c_float), intent(in), contiguous :: weights(:)
    real(c_float), intent(out) :: out
    status = c_weighted_centered_discrepancy_squared_f32(points, int(size(points), c_size_t), dim, weights, int(size(weights), c_size_t), out, c_null_ptr)
  end function qmc_weighted_centered_discrepancy_squared_f32

  function qmc_star_discrepancy_1d(points, work, out) result(status)
    integer(c_int32_t) :: status
    real(c_double), intent(in), contiguous :: points(:)
    real(c_double), intent(out), contiguous :: work(:)
    real(c_double), intent(out) :: out
    status = c_star_discrepancy_1d(points, int(size(points), c_size_t), work, int(size(work), c_size_t), out, c_null_ptr)
  end function qmc_star_discrepancy_1d

  function qmc_star_discrepancy_1d_f32(points, work, out) result(status)
    integer(c_int32_t) :: status
    real(c_float), intent(in), contiguous :: points(:)
    real(c_float), intent(out), contiguous :: work(:)
    real(c_float), intent(out) :: out
    status = c_star_discrepancy_1d_f32(points, int(size(points), c_size_t), work, int(size(work), c_size_t), out, c_null_ptr)
  end function qmc_star_discrepancy_1d_f32

  function qmc_star_discrepancy_2d(points, work, out) result(status)
    integer(c_int32_t) :: status
    real(c_double), intent(in), contiguous :: points(:)
    real(c_double), intent(out), contiguous :: work(:)
    real(c_double), intent(out) :: out
    status = c_star_discrepancy_2d(points, int(size(points), c_size_t), work, int(size(work), c_size_t), out, c_null_ptr)
  end function qmc_star_discrepancy_2d

  function qmc_star_discrepancy_2d_f32(points, work, out) result(status)
    integer(c_int32_t) :: status
    real(c_float), intent(in), contiguous :: points(:)
    real(c_float), intent(out), contiguous :: work(:)
    real(c_float), intent(out) :: out
    status = c_star_discrepancy_2d_f32(points, int(size(points), c_size_t), work, int(size(work), c_size_t), out, c_null_ptr)
  end function qmc_star_discrepancy_2d_f32
end module ricemath_qmc
