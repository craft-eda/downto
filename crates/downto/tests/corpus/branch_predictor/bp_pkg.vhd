-- Branch prediction types: two-bit saturating counters as an enumeration,
-- instruction kinds, and the training rule.
library ieee;
use ieee.std_logic_1164.all;
use ieee.numeric_std.all;

package bp_pkg is
  type counter_t is (strong_not_taken, weak_not_taken, weak_taken, strong_taken);
  type kind_t is (k_other, k_branch, k_jump, k_call, k_ret);

  subtype pc_t is unsigned(15 downto 0);

  type pht_array is array (natural range <>) of counter_t;

  type btb_entry_t is record
    valid  : boolean;
    tag    : natural;
    target : pc_t;
  end record btb_entry_t;
  type btb_array is array (natural range <>) of btb_entry_t;
  type pc_array is array (natural range <>) of pc_t;

  constant EMPTY_BTB : btb_entry_t := (valid => false, tag => 0, target => (others => '0'));

  attribute ram_style : string;
  attribute reset_value : counter_t;

  function train(c : counter_t; taken : boolean) return counter_t;
  function predicts_taken(c : counter_t) return boolean;
  function gshare_index(pc : pc_t; history : unsigned; bits : positive) return natural;
  function is_control(k : kind_t) return boolean;
end package bp_pkg;

package body bp_pkg is
  function train(c : counter_t; taken : boolean) return counter_t is
  begin
    if taken then
      if c = counter_t'high then
        return c;
      end if;
      return counter_t'succ(c);
    elsif c = counter_t'low then
      return c;
    else
      return counter_t'pred(c);
    end if;
  end function train;

  function predicts_taken(c : counter_t) return boolean is
  begin
    return counter_t'pos(c) >= counter_t'pos(weak_taken);
  end function predicts_taken;

  function gshare_index(pc : pc_t; history : unsigned; bits : positive) return natural is
    variable h : unsigned(bits - 1 downto 0) := resize(history, bits);
  begin
    -- Instructions are four bytes: drop the two low address bits.
    return to_integer(pc(bits + 1 downto 2) xor h);
  end function gshare_index;

  function is_control(k : kind_t) return boolean is
  begin
    return k /= k_other;
  end function is_control;
end package body bp_pkg;
