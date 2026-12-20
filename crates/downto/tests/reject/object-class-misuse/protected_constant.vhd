package rng_pkg is
  type lfsr_rng is protected
    procedure seed(value : positive);
    impure function next_value return natural;
  end protected lfsr_rng;
end package rng_pkg;

package body rng_pkg is
  type lfsr_rng is protected body
    variable state : natural := 1;
    procedure seed(value : positive) is
    begin
      state := value;
    end procedure;
    impure function next_value return natural is
    begin
      state := (state * 1103515245 + 12345) mod 2 ** 30;
      return state;
    end function;
  end protected body lfsr_rng;
end package body rng_pkg;

use work.rng_pkg.all;

entity noise_source is
end entity noise_source;

architecture sim of noise_source is
  constant GEN : lfsr_rng;
begin
  run : process is
  begin
    GEN.seed(17);
    report integer'image(GEN.next_value);
    wait;
  end process run;
end architecture sim;
