-- Control store and dispatch table. Each macro operation is a short
-- microprogram; SWAP is a subroutine shared by GCD and MAX.
library ucode_lib;
use ucode_lib.ucode_pkg.all;

package ucode_rom_pkg is
  -- multiply: ACC := A * B by shift and add
  constant MUL_0   : uaddr_t := 0;
  constant MUL_1   : uaddr_t := 1;
  constant MUL_2   : uaddr_t := 2;
  constant MUL_3   : uaddr_t := 3;
  constant MUL_4   : uaddr_t := 4;
  constant MUL_5   : uaddr_t := 5;
  constant MUL_END : uaddr_t := 6;
  -- greatest common divisor by repeated subtraction
  constant GCD_0   : uaddr_t := 8;
  constant GCD_1   : uaddr_t := 9;
  constant GCD_2   : uaddr_t := 10;
  constant GCD_3   : uaddr_t := 11;
  constant GCD_4   : uaddr_t := 12;
  constant GCD_END : uaddr_t := 13;
  constant GCD_RET : uaddr_t := 14;
  -- population count with the loop counter
  constant POP_0   : uaddr_t := 16;
  constant POP_1   : uaddr_t := 17;
  constant POP_2   : uaddr_t := 18;
  constant POP_3   : uaddr_t := 19;
  constant POP_END : uaddr_t := 20;
  -- maximum
  constant MAX_0   : uaddr_t := 24;
  constant MAX_1   : uaddr_t := 25;
  constant MAX_2   : uaddr_t := 26;
  constant MAX_END : uaddr_t := 27;
  -- subroutine: exchange A and B through TMP
  constant SWAP_0  : uaddr_t := 32;
  constant SWAP_1  : uaddr_t := 33;
  constant SWAP_2  : uaddr_t := 34;

  constant LOOP_COUNT : natural := 16;

  constant CONTROL_STORE : control_store_t(uaddr_t) := (
    MUL_0   => op(alu_zero, r_acc, r_acc),
    MUL_1   => branch(c_zero, r_b, MUL_END),
    MUL_2   => branch(c_lsb_clear, r_b, MUL_4),
    MUL_3   => op(alu_add, r_acc, r_acc, r_a),
    MUL_4   => op(alu_shl, r_a, r_a),
    MUL_5   => op(alu_shr, r_b, r_b, seq => seq_jump, target => MUL_1),
    MUL_END => done,

    GCD_0   => branch(c_zero, r_b, GCD_END),
    GCD_1   => branch(c_a_lt_b, r_a, GCD_3, src_b => r_b),
    GCD_2   => op(alu_sub, r_a, r_a, r_b, seq => seq_jump, target => GCD_0),
    GCD_3   => call(SWAP_0),
    GCD_4   => jump(GCD_0),
    GCD_END => op(alu_pass_a, r_acc, r_a),
    GCD_RET => done,

    POP_0   => (seq => seq_next, cond => c_always, target => 0, alu => alu_zero,
                src_a => r_acc, src_b => r_b, dst => r_acc, load_count => true),
    POP_1   => branch(c_lsb_clear, r_a, POP_3),
    POP_2   => op(alu_inc, r_acc, r_acc),
    POP_3   => op(alu_shr, r_a, r_a, seq => seq_loop, target => POP_1),
    POP_END => done,

    MAX_0   => branch(c_a_ge_b, r_a, MAX_2),
    MAX_1   => call(SWAP_0),
    MAX_2   => op(alu_pass_a, r_acc, r_a),
    MAX_END => done,

    SWAP_0  => op(alu_pass_a, r_tmp, r_a),
    SWAP_1  => op(alu_pass_a, r_a, r_b),
    SWAP_2  => op(alu_pass_a, r_b, r_tmp, seq => seq_return),

    others  => done);

  constant DISPATCH : dispatch_t := (
    m_mul      => MUL_0,
    m_gcd      => GCD_0,
    m_popcount => POP_0,
    m_max      => MAX_0);
end package ucode_rom_pkg;
