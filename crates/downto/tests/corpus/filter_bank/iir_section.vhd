library ieee;
use ieee.std_logic_1164.all;
use ieee.numeric_std.all;

-- One-pole low-pass section: y += (x - y) / 2**SHIFT.
entity iir_section is
  generic (WIDTH : positive := 16; SHIFT : natural := 2);
  port (
    clk : in  std_ulogic;
    x   : in  signed(WIDTH - 1 downto 0);
    y   : out signed(WIDTH - 1 downto 0)
  );
end entity iir_section;

architecture direct of iir_section is
  signal acc : signed(WIDTH + SHIFT downto 0) := (others => '0');
begin
  step : process (clk) is
  begin
    if rising_edge(clk) then
      acc <= acc + resize(x, acc'length) - shift_right(acc, SHIFT);
    end if;
  end process step;
  y <= resize(shift_right(acc, SHIFT), WIDTH);
end architecture direct;

architecture pipelined of iir_section is
  signal x_q : signed(WIDTH - 1 downto 0) := (others => '0');
  signal acc : signed(WIDTH + SHIFT downto 0) := (others => '0');
begin
  step : process (clk) is
  begin
    if rising_edge(clk) then
      x_q <= x;
      acc <= acc + resize(x_q, acc'length) - shift_right(acc, SHIFT);
      y   <= resize(shift_right(acc, SHIFT), WIDTH);
    end if;
  end process step;
end architecture pipelined;
