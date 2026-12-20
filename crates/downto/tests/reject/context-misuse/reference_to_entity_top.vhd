library ieee;
context work.sync2;
use ieee.std_logic_1164.all;

entity cdc_flags is
  generic (FLAGS : positive := 4);
  port (
    dst_clk : in  std_ulogic;
    src     : in  std_ulogic_vector(FLAGS - 1 downto 0);
    dst     : out std_ulogic_vector(FLAGS - 1 downto 0)
  );
end entity cdc_flags;

architecture rtl of cdc_flags is
begin
  per_flag : for i in 0 to FLAGS - 1 generate
    sync : entity work.sync2
      port map (clk => dst_clk, d => src(i), q => dst(i));
  end generate per_flag;
end architecture rtl;
