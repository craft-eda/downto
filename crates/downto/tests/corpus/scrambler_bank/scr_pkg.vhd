-- Self-synchronising (multiplicative) scramblers of the form
-- s[n] = d[n] xor s[n - TAP] xor s[n - DEGREE], processed a word at a time
-- with bit 0 of a word first on the line.
library ieee;
use ieee.std_logic_1164.all;

package scr_pkg is
  type poly_t is record
    degree : positive;
    tap    : positive;
  end record poly_t;

  type poly_table_t is array (natural range <>) of poly_t;

  constant POLYS : poly_table_t := (
    (degree => 7, tap => 4),
    (degree => 15, tap => 14),
    (degree => 23, tap => 18),
    (degree => 31, tap => 28),
    (degree => 58, tap => 39));

  constant MAX_DEGREE : positive := 58;

  -- State bit k holds the line bit sent k bits ago; unused bits stay zero.
  subtype state_t is std_ulogic_vector(1 to MAX_DEGREE);

  type step_t is record
    state : state_t;
    word  : std_ulogic_vector;
  end record step_t;

  function poly (sel : natural) return poly_t;
  function scramble (p : poly_t; s : state_t; d : std_ulogic_vector) return step_t;
  function descramble (p : poly_t; s : state_t; r : std_ulogic_vector) return step_t;
  function seed_state (p : poly_t; seed : natural) return state_t;
  function ones (v : std_ulogic_vector) return natural;
end package scr_pkg;

package body scr_pkg is
  function poly (sel : natural) return poly_t is
  begin
    return POLYS(sel mod POLYS'length);
  end function poly;

  function shift_in (p : poly_t; s : state_t; b : std_ulogic) return state_t is
    variable n : state_t := (others => '0');
  begin
    n(1) := b;
    n(2 to p.degree) := s(1 to p.degree - 1);
    return n;
  end function shift_in;

  function scramble (p : poly_t; s : state_t; d : std_ulogic_vector) return step_t is
    variable st  : state_t := s;
    variable o   : std_ulogic_vector(d'length - 1 downto 0);
    alias din    : std_ulogic_vector(d'length - 1 downto 0) is d;
    variable b   : std_ulogic;
  begin
    for i in 0 to d'length - 1 loop
      b    := din(i) xor st(p.tap) xor st(p.degree);
      o(i) := b;
      st   := shift_in(p, st, b);
    end loop;
    return (state => st, word => o);
  end function scramble;

  function descramble (p : poly_t; s : state_t; r : std_ulogic_vector) return step_t is
    variable st : state_t := s;
    variable o  : std_ulogic_vector(r'length - 1 downto 0);
    alias rin   : std_ulogic_vector(r'length - 1 downto 0) is r;
  begin
    for i in 0 to r'length - 1 loop
      o(i) := rin(i) xor st(p.tap) xor st(p.degree);
      st   := shift_in(p, st, rin(i));
    end loop;
    return (state => st, word => o);
  end function descramble;

  function seed_state (p : poly_t; seed : natural) return state_t is
    variable st : state_t := (others => '0');
    variable x  : natural := seed mod 65537;
  begin
    for k in 1 to p.degree loop
      x     := (x * 75 + 74) mod 65537;
      st(k) := '1' when x mod 4 >= 2 else '0';
    end loop;
    return st;
  end function seed_state;

  function ones (v : std_ulogic_vector) return natural is
    variable n : natural := 0;
  begin
    for i in v'range loop
      if v(i) = '1' then
        n := n + 1;
      end if;
    end loop;
    return n;
  end function ones;
end package body scr_pkg;
