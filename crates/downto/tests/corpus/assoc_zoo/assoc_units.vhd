-- Units whose ports the testbench associates in different ways.
library ieee;
use ieee.std_logic_1164.all;
use ieee.numeric_std.all;
use work.assoc_pkg.all;

-- Sums bytes; reset and the overflow flag are optional.
entity byte_accum is
  generic (
    LIMIT : natural  := 65535;
    STEP  : positive := 1
  );
  port (
    clk      : in  std_ulogic;
    rst      : in  std_ulogic := '0';
    din      : in  byte_t;
    valid    : in  std_ulogic;
    sum      : out unsigned(15 downto 0);
    count    : out natural;
    overflow : out std_ulogic
  );
end entity byte_accum;

architecture rtl of byte_accum is
  signal acc : natural range 0 to 65535 := 0;
  signal n   : natural := 0;
  signal ovf : std_ulogic := '0';
begin
  process (clk) is
    variable next_acc : natural;
  begin
    if rising_edge(clk) then
      if rst = '1' then
        acc <= 0;
        n   <= 0;
        ovf <= '0';
      elsif valid = '1' then
        next_acc := acc + to_integer(din) * STEP;
        if next_acc > LIMIT then
          ovf <= '1';
          acc <= next_acc mod (LIMIT + 1);
        else
          acc <= next_acc;
        end if;
        n <= n + 1;
      end if;
    end if;
  end process;

  sum      <= to_unsigned(acc, 16);
  count    <= n;
  overflow <= ovf;
end architecture rtl;

library ieee;
use ieee.std_logic_1164.all;
use ieee.numeric_std.all;
use work.assoc_pkg.all;

-- Reverses the byte order of a four-byte word.
entity byte_swap is
  port (
    bytes_in  : in  byte_array(0 to 3);
    bytes_out : out byte_array(0 to 3);
    word_out  : out unsigned(31 downto 0)
  );
end entity byte_swap;

architecture rtl of byte_swap is
begin
  reverse : for i in 0 to 3 generate
    bytes_out(i) <= bytes_in(3 - i);
  end generate reverse;
  word_out <= bytes_in(3) & bytes_in(2) & bytes_in(1) & bytes_in(0);
end architecture rtl;

library ieee;
use ieee.std_logic_1164.all;
use ieee.numeric_std.all;
use work.assoc_pkg.all;

-- A span comparator with a record port.
entity span_check is
  port (
    span   : in  span_t;
    value  : in  integer;
    inside : out boolean;
    width  : out natural
  );
end entity span_check;

architecture rtl of span_check is
begin
  inside <= value >= span.lo and value <= span.hi;
  width  <= width_of(span);
end architecture rtl;
