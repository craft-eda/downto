-- Combinational radix-4 Booth multiplier: a generate loop recodes each digit
-- and selects its partial product; a registered adder sums them.
library ieee;
use ieee.std_logic_1164.all;
use ieee.numeric_std.all;
library arith_lib;
use arith_lib.booth_pkg.all;

entity booth_array is
  generic (WIDTH : positive := 12);
  port (
    clk     : in  std_ulogic;
    a       : in  signed(WIDTH - 1 downto 0);
    b       : in  signed(WIDTH - 1 downto 0);
    product : out signed(2 * WIDTH - 1 downto 0)
  );
end entity booth_array;

architecture parallel of booth_array is
  constant DIGS : positive := (WIDTH + 1) / 2;
  constant PW   : positive := 2 * WIDTH;
  type pp_array is array (0 to DIGS - 1) of signed(PW - 1 downto 0);
  signal pps    : pp_array;
  signal ext    : std_ulogic_vector(2 * DIGS downto 0);
  signal a_wide : signed(PW - 1 downto 0);
  attribute algorithm of parallel : architecture is "radix-4 booth, parallel";
begin
  ext    <= std_ulogic_vector(resize(b, 2 * DIGS)) & '0';
  a_wide <= resize(a, PW);

  rows : for i in 0 to DIGS - 1 generate
    signal triple : std_ulogic_vector(2 downto 0);
    signal row    : signed(PW - 1 downto 0);
  begin
    triple <= ext(2 * i + 2 downto 2 * i);
    with triple select row <=
      (others => '0')          when "000" | "111",
      a_wide                   when "001" | "010",
      shift_left(a_wide, 1)    when "011",
      -shift_left(a_wide, 1)   when "100",
      -a_wide                  when "101" | "110",
      (others => 'X')          when others;
    pps(i) <= shift_left(row, 2 * i);
  end generate rows;

  sum : process (clk) is
    variable total : signed(PW - 1 downto 0);
  begin
    if rising_edge(clk) then
      total := (others => '0');
      for i in pps'range loop
        total := total + pps(i);
      end loop;
      product <= total;
    end if;
  end process sum;
end architecture parallel;
