-- Microinstruction format of a horizontally microcoded datapath with four
-- registers, a call stack and a loop counter.
library ieee;
use ieee.std_logic_1164.all;
use ieee.numeric_std.all;

package ucode_pkg is
  constant UADDR_MAX : natural := 63;
  subtype uaddr_t is natural range 0 to UADDR_MAX;
  subtype data_t is unsigned(15 downto 0);

  type seq_t is (seq_next, seq_jump, seq_branch, seq_call, seq_return, seq_loop, seq_done);
  type cond_t is (c_always, c_zero, c_lsb_clear, c_a_lt_b, c_a_ge_b);
  type alu_t is (alu_nop, alu_zero, alu_pass_a, alu_add, alu_sub, alu_inc, alu_shl, alu_shr);
  type reg_sel_t is (r_a, r_b, r_acc, r_tmp);
  type macro_op_t is (m_mul, m_gcd, m_popcount, m_max);

  type uinstr_t is record
    seq        : seq_t;
    cond       : cond_t;
    target     : uaddr_t;
    alu        : alu_t;
    src_a      : reg_sel_t;
    src_b      : reg_sel_t;
    dst        : reg_sel_t;
    load_count : boolean;
  end record uinstr_t;

  type control_store_t is array (uaddr_t range <>) of uinstr_t;
  type dispatch_t is array (macro_op_t) of uaddr_t;
  type reg_file_t is array (reg_sel_t) of data_t;

  constant UNOP : uinstr_t := (
    seq => seq_next, cond => c_always, target => 0, alu => alu_nop,
    src_a => r_a, src_b => r_b, dst => r_acc, load_count => false);

  -- Micro-assembler helpers.
  function op(alu    : alu_t;
              dst    : reg_sel_t;
              src_a  : reg_sel_t;
              src_b  : reg_sel_t := r_b;
              seq    : seq_t     := seq_next;
              target : uaddr_t   := 0) return uinstr_t;
  function branch(cond : cond_t; src_a : reg_sel_t; target : uaddr_t;
                  src_b : reg_sel_t := r_b) return uinstr_t;
  function jump(target : uaddr_t) return uinstr_t;
  function call(target : uaddr_t) return uinstr_t;
  function done return uinstr_t;

  function alu(f : alu_t; a, b : data_t) return data_t;
  function holds(c : cond_t; a, b : data_t) return boolean;
end package ucode_pkg;

package body ucode_pkg is
  function op(alu    : alu_t;
              dst    : reg_sel_t;
              src_a  : reg_sel_t;
              src_b  : reg_sel_t := r_b;
              seq    : seq_t     := seq_next;
              target : uaddr_t   := 0) return uinstr_t is
    variable u : uinstr_t := UNOP;
  begin
    u.alu    := alu;
    u.dst    := dst;
    u.src_a  := src_a;
    u.src_b  := src_b;
    u.seq    := seq;
    u.target := target;
    return u;
  end function op;

  function branch(cond : cond_t; src_a : reg_sel_t; target : uaddr_t;
                  src_b : reg_sel_t := r_b) return uinstr_t is
  begin
    return (seq => seq_branch, cond => cond, target => target, alu => alu_nop,
            src_a => src_a, src_b => src_b, dst => r_acc, load_count => false);
  end function branch;

  function jump(target : uaddr_t) return uinstr_t is
    variable u : uinstr_t := UNOP;
  begin
    u.seq    := seq_jump;
    u.target := target;
    return u;
  end function jump;

  function call(target : uaddr_t) return uinstr_t is
    variable u : uinstr_t := jump(target);
  begin
    u.seq := seq_call;
    return u;
  end function call;

  function done return uinstr_t is
    variable u : uinstr_t := UNOP;
  begin
    u.seq := seq_done;
    return u;
  end function done;

  function alu(f : alu_t; a, b : data_t) return data_t is
  begin
    case f is
      when alu_nop | alu_pass_a => return a;
      when alu_zero  => return (data_t'range => '0');
      when alu_add   => return a + b;
      when alu_sub   => return a - b;
      when alu_inc   => return a + 1;
      when alu_shl   => return shift_left(a, 1);
      when alu_shr   => return shift_right(a, 1);
    end case;
  end function alu;

  function holds(c : cond_t; a, b : data_t) return boolean is
  begin
    case c is
      when c_always    => return true;
      when c_zero      => return a = 0;
      when c_lsb_clear => return a(0) = '0';
      when c_a_lt_b    => return a < b;
      when c_a_ge_b    => return a >= b;
    end case;
  end function holds;
end package body ucode_pkg;
