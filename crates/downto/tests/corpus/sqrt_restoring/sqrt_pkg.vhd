-- Restoring integer square root: each step brings down two radicand bits
-- and decides one root bit by a trial subtraction.
library ieee;
use ieee.std_logic_1164.all;
use ieee.numeric_std.all;

package sqrt_pkg is
  -- Partial state between steps, sized for a ROOT_BITS-bit root.
  type sqrt_state is record
    radicand  : unsigned(63 downto 0);  -- remaining bits, consumed from the top
    remainder : unsigned(33 downto 0);
    root      : unsigned(31 downto 0);
  end record sqrt_state;
  type sqrt_state_array is array (natural range <>) of sqrt_state;

  constant EMPTY_STATE : sqrt_state := (radicand => (others => '0'), remainder => (others => '0'),
                                        root => (others => '0'));

  function load(x : unsigned; root_bits : positive) return sqrt_state;
  procedure restoring_step(variable s : inout sqrt_state; constant root_bits : in positive);
  -- Property check: root * root <= x < (root + 1) * (root + 1).
  function is_root(x : unsigned; root : unsigned) return boolean;
  -- Remainder x - root * root.
  function residue(x : unsigned; root : unsigned) return unsigned;
end package sqrt_pkg;

package body sqrt_pkg is
  function load(x : unsigned; root_bits : positive) return sqrt_state is
    variable s : sqrt_state := EMPTY_STATE;
  begin
    -- Left-align the 2 * root_bits radicand in the 64-bit shift register.
    s.radicand := shift_left(resize(x, 64), 64 - 2 * root_bits);
    return s;
  end function load;

  procedure restoring_step(variable s : inout sqrt_state; constant root_bits : in positive) is
    variable trial : unsigned(33 downto 0);
    variable r     : unsigned(33 downto 0);
  begin
    r     := s.remainder(31 downto 0) & s.radicand(63 downto 62);
    trial := s.root(31 downto 0) & "01";
    s.radicand := s.radicand sll 2;
    if r >= trial then
      s.remainder := r - trial;
      s.root      := s.root(30 downto 0) & '1';
    else
      s.remainder := r;
      s.root      := s.root(30 downto 0) & '0';
    end if;
  end procedure restoring_step;

  function is_root(x : unsigned; root : unsigned) return boolean is
    constant W    : positive := x'length + 2;
    constant SQ   : unsigned(2 * root'length - 1 downto 0) := root * root;
    constant NEXT_SQ : unsigned(2 * root'length + 1 downto 0)
      := (resize(root, root'length + 1) + 1) * (resize(root, root'length + 1) + 1);
  begin
    return resize(SQ, W) <= resize(x, W) and resize(x, W) < resize(NEXT_SQ, W);
  end function is_root;

  function residue(x : unsigned; root : unsigned) return unsigned is
    constant W : positive := x'length + 2;
  begin
    return resize(x, W) - resize(root * root, W);
  end function residue;
end package body sqrt_pkg;
