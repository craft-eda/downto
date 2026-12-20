library ieee;
use ieee.std_logic_1164.all;
use ieee.numeric_std.all;

-- Gray-coded counter suitable for crossing clock domains.
entity gray_counter is
  generic (WIDTH : positive := 6);
  port (
    clk    : in  std_ulogic;
    rst    : in  std_ulogic;
    enable : in  std_ulogic;
    gray   : out std_ulogic_vector(WIDTH - 1 downto 0);
    binary : out unsigned(WIDTH - 1 downto 0)
  );
end entity gray_counter;

architecture rtl of gray_counter is
  package codes is new work.gray_generic_pkg generic map (WIDTH => WIDTH);
  use codes.all;

  signal state : code_t := ZERO;
begin
  count : process (clk) is
  begin
    if rising_edge(clk) then
      if rst = '1' then
        state <= ZERO;
      elsif enable = '1' then
        state <= increment(state);
      end if;
    end if;
  end process count;

  gray   <= state;
  binary <= to_binary(state);
end architecture rtl;

library ieee;
use ieee.std_logic_1164.all;
use ieee.numeric_std.all;
use work.gray4_pkg;
use work.gray12_pkg;

-- Converters for two fixed-width buses sharing one generic package.
entity gray_bridge is
  port (
    nibble_bin : in  unsigned(3 downto 0);
    nibble     : out gray4_pkg.code_t;
    word       : in  gray12_pkg.code_t;
    word_bin   : out unsigned(11 downto 0)
  );
end entity gray_bridge;

architecture rtl of gray_bridge is
begin
  nibble   <= gray4_pkg.to_gray(nibble_bin);
  word_bin <= gray12_pkg.to_binary(word);
end architecture rtl;
