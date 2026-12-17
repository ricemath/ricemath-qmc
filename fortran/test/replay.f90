! Replays the rows of tests/fixtures/points.tsv and integers.tsv through the Fortran binding,
! and checks that input the C library rejects gives a status and does not stop the program.
! The fixture folder is the environment variable RICEMATH_FIXTURES, else ../tests/fixtures.
program replay
  use, intrinsic :: iso_c_binding
  use ricemath_qmc
  implicit none
  integer :: failures = 0, checked = 0, rejected = 0
  character(len=:), allocatable :: dir

  dir = fixture_dir()
  call replay_file(dir // "/points.tsv", .false.)
  call replay_file(dir // "/integers.tsv", .true.)
  call check_errors()
  call check_version()
  print "(a,i0,a,i0,a,i0,a)", "replay: ", checked, " values checked, ", rejected, " rejections checked, ", &
    failures, " failures"
  if (checked < 1000 .or. rejected < 1) then
    print "(a)", "replay: too few rows were replayed"
    error stop 1
  end if
  if (failures > 0) error stop 1

contains

  function fixture_dir() result(d)
    character(len=:), allocatable :: d
    character(len=1024) :: buf
    integer :: n, st
    call get_environment_variable("RICEMATH_FIXTURES", buf, n, st)
    if (st == 0 .and. n > 0) then
      d = buf(1:n)
    else
      d = "../tests/fixtures"
    end if
  end function fixture_dir

  subroutine fail(msg)
    character(len=*), intent(in) :: msg
    failures = failures + 1
    if (failures <= 20) print "(a)", "FAIL: " // msg
  end subroutine fail

  ! Split a tab-separated line into fields.
  subroutine split(line, f, nf)
    character(len=*), intent(in) :: line
    character(len=256), intent(out) :: f(16)
    integer, intent(out) :: nf
    integer :: i, s
    nf = 0
    f = ""
    s = 1
    do i = 1, len_trim(line) + 1
      if (i > len_trim(line) .or. line(i:i) == char(9)) then
        if (nf < 16) then
          nf = nf + 1
          f(nf) = line(s:i - 1)
        end if
        s = i + 1
      end if
    end do
  end subroutine split

  ! Decimal text of an unsigned 64-bit number to the signed integer with the same bits.
  function u64(s) result(v)
    character(len=*), intent(in) :: s
    integer(c_int64_t) :: v
    integer(16) :: acc
    integer :: i
    acc = 0
    do i = 1, len_trim(s)
      acc = acc * 10 + (iachar(s(i:i)) - iachar("0"))
    end do
    if (acc >= 2_16**63) acc = acc - 2_16**64
    v = int(acc, c_int64_t)
  end function u64

  function present_(s) result(b)
    character(len=*), intent(in) :: s
    logical :: b
    b = trim(s) /= "-"
  end function present_

  function near(x, o) result(b)
    real(c_double), intent(in) :: x, o
    logical :: b
    b = abs(x - o) <= 4.0_c_double * spacing(max(abs(o), tiny(1.0_c_double)))
  end function near

  subroutine replay_file(path, ints)
    character(len=*), intent(in) :: path
    logical, intent(in) :: ints
    character(len=4096) :: line
    character(len=256) :: f(16)
    integer :: u, ios, nf, ocol, ecol
    open (newunit=u, file=path, status="old", action="read", iostat=ios)
    if (ios /= 0) then
      call fail("cannot open " // path)
      return
    end if
    ocol = 8
    ecol = merge(9, 12, ints)
    do
      read (u, "(a)", iostat=ios) line
      if (ios /= 0) exit
      if (line(1:1) == "#" .or. line(1:8) == "function") cycle
      call split(line, f, nf)
      call row(trim(f(1)), f, ocol, ecol)
    end do
    close (u)
  end subroutine replay_file

  subroutine row(name, f, ocol, ecol)
    character(len=*), intent(in) :: name
    character(len=256), intent(in) :: f(16)
    integer, intent(in) :: ocol, ecol
    integer(c_int64_t) :: n, a, b, st, iout(1), gen(64)
    integer(c_int64_t), allocatable :: ia(:)
    real(c_double), allocatable :: out(:)
    real(c_double) :: x, o
    type(qmc_fraction) :: fr
    integer :: dim, j
    logical :: err, handled
    integer(c_int32_t) :: s

    err = present_(f(ecol))
    n = 0
    a = 0
    b = 0
    if (present_(f(3))) n = u64(f(3))
    if (present_(f(5))) a = u64(f(5))
    if (present_(f(6))) b = u64(f(6))
    read (f(4), *) dim
    j = -1
    if (present_(f(7))) read (f(7), *) j
    handled = .true.
    st = 0
    iout = 0
    gen = 0
    x = 0
    o = 0
    if (.not. err .and. ocol == 8 .and. present_(f(8))) then
      if (index("radical_inverse van_der_corput unit_from_u64 halton_point scrambled_radical_inverse " // &
                "scrambled_halton_point leaped_halton_point hammersley_point", trim(f(1))) > 0) read (f(8), *) o
    end if
    allocate (out(max(dim, 0)))
    out = 0
    select case (name)
    case ("radical_inverse")
      s = qmc_radical_inverse(n, int(a, c_int32_t), x)
      out(1) = x
    case ("van_der_corput")
      s = qmc_van_der_corput(n, x)
      out(1) = x
    case ("unit_from_u64")
      s = qmc_unit_from_u64(n, x)
      out(1) = x
    case ("scrambled_radical_inverse")
      s = qmc_scrambled_radical_inverse(n, int(a, c_int32_t), b, x)
      out(1) = x
    case ("halton_point")
      s = qmc_halton_point(n, out)
    case ("scrambled_halton_point")
      s = qmc_scrambled_halton_point(n, b, out)
    case ("leaped_halton_point")
      s = qmc_leaped_halton_point(n, a, out)
    case ("hammersley_point")
      s = qmc_hammersley_point(n, a, out)
    case default
      handled = .false.
    end select
    if (handled) then
      call finish_f(name, err, s, out, j, o)
      return
    end if

    handled = .true.
    if (allocated(ia)) deallocate (ia)
    allocate (ia(max(dim, 2)))
    ia = 0
    select case (name)
    case ("mix64")
      s = qmc_mix64(n, iout(1))
      ia(1) = iout(1)
    case ("dimension_seed")
      s = qmc_dimension_seed(n, a, iout(1))
      ia(1) = iout(1)
    case ("nth_prime")
      block
        integer(c_int32_t) :: p
        s = c_nth_prime_wrapper(n, p)
        ia(1) = p
      end block
    case ("owen_scramble_u64")
      s = qmc_owen_scramble_u64(n, b, iout(1))
      ia(1) = iout(1)
    case ("sobol_point_u64")
      s = qmc_sobol_point_u64(n, ia(1:dim))
    case ("korobov_generator")
      s = qmc_korobov_generator(a, b, ia(1:dim))
    case ("radical_inverse_exact")
      s = qmc_radical_inverse_exact(n, int(a, c_int32_t), fr)
      if (j == 0) ia(1) = fr%num_lo
      if (j == 1) ia(1) = fr%den_lo
      if (s == 0 .and. (fr%num_hi /= 0 .or. fr%den_hi /= 0)) then
        deallocate (out)
        return
      end if
    case default
      handled = .false.
    end select
    if (.not. handled) then
      deallocate (out)
      return
    end if
    if (err) then
      rejected = rejected + 1
      if (s == 0) call fail(name // ": error row gave status 0")
    else
      checked = checked + 1
      if (s /= 0) then
        call fail(name // ": status not 0")
      else if (name == "radical_inverse_exact") then
        if (ia(1) /= u64(f(8))) call fail(name // ": exact value differs")
      else if (j >= 0) then
        if (ia(j + 1) /= u64(f(8))) call fail(name // ": integer differs, n=" // trim(f(3)))
      end if
    end if
    deallocate (out)
  end subroutine row

  function c_nth_prime_wrapper(jj, p) result(s)
    integer(c_int64_t), intent(in) :: jj
    integer(c_int32_t), intent(out) :: p
    integer(c_int32_t) :: s
    s = qmc_nth_prime(int(jj, c_size_t), p)
  end function c_nth_prime_wrapper

  subroutine finish_f(name, err, s, out, j, o)
    character(len=*), intent(in) :: name
    logical, intent(in) :: err
    integer(c_int32_t), intent(in) :: s
    real(c_double), intent(in) :: out(:), o
    integer, intent(in) :: j
    if (err) then
      rejected = rejected + 1
      if (s == 0) call fail(name // ": error row gave status 0")
      return
    end if
    checked = checked + 1
    if (s /= 0) then
      call fail(name // ": status not 0")
    else if (j >= 0 .and. j < size(out)) then
      if (.not. near(out(j + 1), o)) call fail(name // ": value differs")
    end if
  end subroutine finish_f

  subroutine check_errors()
    real(c_double) :: x, e(3), pts(6), d
    integer(c_int32_t) :: s
    real(c_double), allocatable :: empty(:)
    s = qmc_radical_inverse(5_c_int64_t, 1_c_int32_t, x)
    if (s == 0 .or. qmc_error_kind(s) /= QMC_INVALID_INPUT) call fail("base 1 must be invalid_input")
    s = qmc_radical_inverse(5_c_int64_t, 0_c_int32_t, x)
    if (s == 0) call fail("base 0 must fail")
    allocate (empty(0))
    s = qmc_halton_point(3_c_int64_t, empty)
    if (s == 0) call fail("empty out must fail")
    e = 0
    s = qmc_halton_point(3_c_int64_t, e)
    if (s /= 0) call fail("halton_point of 3 values must pass")
    pts = 0.5_c_double
    s = qmc_l2_star_discrepancy_squared(pts, 4_c_size_t, d)
    if (s == 0) call fail("points length that is not a multiple of dim must fail")
    s = qmc_l2_star_discrepancy_squared(pts, 3_c_size_t, d)
    if (s /= 0) call fail("discrepancy of 2 points in 3 dimensions must pass")
    if (qmc_error_kind_name(QMC_INVALID_INPUT) /= "invalid_input") call fail("kind name")
    rejected = rejected + 5
    checked = checked + 2
  end subroutine check_errors

  subroutine check_version()
    if (len(qmc_version()) < 5) call fail("version text is too short")
    print "(a)", "C library version " // qmc_version()
  end subroutine check_version

end program replay
