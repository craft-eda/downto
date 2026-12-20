library ieee;
use ieee.std_logic_1164.all;
use ieee.numeric_std.all;
use work.units_pkg.all;

-- Baud-rate tick generator sized from a physical clock frequency.
entity baud_gen is
  generic (
    CLK_FREQ      : frequency := 100 MHz;
    BAUD       : positive  := 115_200;
    OVERSAMPLE : positive  := 16;
    TOLERANCE  : real      := 2.5e-2
  );
  port (
    clk   : in  std_ulogic;
    rst   : in  std_ulogic;
    tick  : out std_ulogic;
    count : out unsigned(bits_for(divisor(CLK_FREQ, BAUD * OVERSAMPLE)) - 1 downto 0)
  );
end entity baud_gen;

architecture rtl of baud_gen is
  constant DIV    : positive := divisor(CLK_FREQ, BAUD * OVERSAMPLE);
  constant ERR    : real     := rate_error(CLK_FREQ, BAUD * OVERSAMPLE);
  constant PERIOD : time     := period_of(CLK_FREQ);

  signal counter : natural range 0 to DIV - 1;
begin
  assert ERR <= TOLERANCE
    report "baud error " & real'image(ERR * 100.0) & "% at clock period "
         & time'image(PERIOD) severity failure;

  divide : process (clk) is
  begin
    if rising_edge(clk) then
      tick <= '0';
      if rst = '1' then
        counter <= 0;
      elsif counter = DIV - 1 then
        counter <= 0;
        tick <= '1';
      else
        counter <= counter + 1;
      end if;
    end if;
  end process divide;

  count <= to_unsigned(counter, count'length);
end architecture rtl;
