-- Test program for the accumulator CPU, assembled from the helper
-- functions. Running sums of N down to 1, then a Fibonacci sequence, then
-- a few logic operations on the results, then conditional jumps on
-- words whose sign bit and bit 0 differ.
library cpu_lib;
use cpu_lib.accum_isa_pkg.all;

package accum_prog_pkg is
  -- Data memory map.
  constant CNT  : operand_t := 0;
  constant SUM  : operand_t := 1;
  constant ONE  : operand_t := 2;
  constant FA   : operand_t := 3;
  constant FB   : operand_t := 4;
  constant TMP  : operand_t := 5;
  constant MASK : operand_t := 6;

  function make_program(sum_n : operand_t; fib_n : operand_t) return program_t;
end package accum_prog_pkg;

package body accum_prog_pkg is
  function make_program(sum_n : operand_t; fib_n : operand_t) return program_t is
    constant SUM_LOOP : operand_t := 6;
    constant FIB_INIT : operand_t := 15;
    constant FIB_LOOP : operand_t := 21;
    constant TAIL     : operand_t := 34;
    constant ODD      : operand_t := 55;
    constant EVEN     : operand_t := 60;
    constant prog : program_t := (
      -- 0: initialise counter, sum and the constant one
      ldi(sum_n), sta(CNT), ldi(0), sta(SUM), ldi(1), sta(ONE),
      -- 6: sum loop
      lda(SUM), add(CNT), sta(SUM), output, lda(CNT), sub(ONE), sta(CNT),
      jz(FIB_INIT), jmp(SUM_LOOP),
      -- 15: Fibonacci initialisation
      ldi(0), sta(FA), ldi(1), sta(FB), ldi(fib_n), sta(CNT),
      -- 21: Fibonacci loop
      lda(FA), add(FB), output, sta(TMP), lda(FB), sta(FA), lda(TMP), sta(FB),
      lda(CNT), sub(ONE), sta(CNT), jz(TAIL), jmp(FIB_LOOP),
      -- 34: logic tail
      ldi(16#F0#), sta(MASK), lda(SUM), and_m(MASK), output,
      lda(SUM), or_m(MASK), shl, output, xor_m(FB), shr, output,
      ldi(0), sub(ONE), jn(50), output,
      -- 50: output after the jump
      shr, output,
      -- 52: one is odd but not negative: jn falls through to the output
      lda(ONE), jn(ODD), output,
      -- 55: -2 is negative but even: jn skips the output
      ldi(0), sub(ONE), shl, jn(EVEN), output,
      -- 60: final output and halt
      shr, output, halt);
  begin
    return prog;
  end function make_program;
end package body accum_prog_pkg;
