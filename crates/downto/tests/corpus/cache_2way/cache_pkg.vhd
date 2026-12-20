-- Types shared by the two-way set-associative cache, its backing memory
-- and the testbench.
library ieee;
use ieee.std_logic_1164.all;
use ieee.numeric_std.all;

package cache_pkg is
  subtype word_t is std_ulogic_vector(31 downto 0);
  type line_t is array (natural range <>) of word_t;

  type way_meta_t is record
    valid : boolean;
    dirty : boolean;
    tag   : natural;
  end record way_meta_t;

  constant WAYS : positive := 2;
  subtype way_t is natural range 0 to WAYS - 1;
  type set_meta_t is array (way_t) of way_meta_t;
  type meta_array is array (natural range <>) of set_meta_t;
  type data_array is array (natural range <>) of line_t;

  constant INVALID_SET : set_meta_t := (others => (valid => false, dirty => false, tag => 0));

  type cache_stats_t is record
    hits       : natural;
    misses     : natural;
    writebacks : natural;
    refills    : natural;
  end record cache_stats_t;

  constant NO_STATS : cache_stats_t := (others => 0);

  function log2(n : positive) return natural;
  function is_pow2(n : positive) return boolean;
  -- Deterministic initial contents of the backing store.
  function init_word(addr : natural) return word_t;
  function other(w : way_t) return way_t;
end package cache_pkg;

package body cache_pkg is
  function log2(n : positive) return natural is
    variable r : natural := 0;
    variable v : positive := 1;
  begin
    while v < n loop
      v := v * 2;
      r := r + 1;
    end loop;
    return r;
  end function log2;

  function is_pow2(n : positive) return boolean is
  begin
    return 2 ** log2(n) = n;
  end function is_pow2;

  function init_word(addr : natural) return word_t is
    variable v : unsigned(31 downto 0);
  begin
    v := to_unsigned(addr, 32);
    return std_ulogic_vector((v(15 downto 0) & not v(15 downto 0)) xor x"5A5A0000");
  end function init_word;

  function other(w : way_t) return way_t is
  begin
    return WAYS - 1 - w;
  end function other;
end package body cache_pkg;
