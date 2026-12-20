library ieee;
use ieee.std_logic_1164.all;

package sync_types is
  type sync_style is (SINGLE, DOUBLE, TRIPLE);
end package sync_types;

library ieee;
use ieee.std_logic_1164.all;
use work.sync_types.all;

entity sync_bit is
  generic (STYLE : sync_style := DOUBLE);
  port (clk : in std_ulogic; d : in std_ulogic; q : out std_ulogic);
end entity sync_bit;

architecture rtl of sync_bit is
  signal s1, s2, s3 : std_ulogic := '0';
begin
  chain : case STYLE generate
    when one : SINGLE =>
      s1 <= d when rising_edge(clk);
      q  <= s1;
    when two : DOUBLE =>
      s1 <= d when rising_edge(clk);
      s2 <= s1 when rising_edge(clk);
      q  <= s2;
  end generate chain;
end architecture rtl;
