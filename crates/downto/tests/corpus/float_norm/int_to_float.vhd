-- Two-stage integer to single-precision converter: register the input, then
-- convert with round-to-nearest-even.
library ieee;
use ieee.std_logic_1164.all;
use ieee.numeric_std.all;
library fp_lib;
use fp_lib.fp_fields_pkg.all;

entity int_to_float is
  generic (IN_BITS : positive range 2 to 32 := 32);
  port (
    clk       : in  std_ulogic;
    in_valid  : in  std_ulogic;
    x         : in  signed(IN_BITS - 1 downto 0);
    out_valid : out std_ulogic;
    word      : out word_t
  );
end entity int_to_float;

architecture rtl of int_to_float is
  signal x_r     : signed(IN_BITS - 1 downto 0) := (others => '0');
  signal valid_r : std_ulogic := '0';
begin
  stage1 : process (clk) is
  begin
    if rising_edge(clk) then
      x_r     <= x;
      valid_r <= in_valid;
    end if;
  end process stage1;

  stage2 : process (clk) is
  begin
    if rising_edge(clk) then
      out_valid <= valid_r;
      word      <= int_to_word(x_r);
    end if;
  end process stage2;
end architecture rtl;
