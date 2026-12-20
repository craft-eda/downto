library ieee;
use ieee.std_logic_1164.all;

entity bypass_reg is
  generic (PIPELINED : boolean := true);
  port (
    clk    : in  std_ulogic;
    bypass : in  std_ulogic;
    d      : in  std_ulogic_vector(15 downto 0);
    q      : out std_ulogic_vector(15 downto 0)
  );
end entity bypass_reg;

architecture rtl of bypass_reg is
begin
  stage : if bypass = '0' generate
    process (clk) is
    begin
      if rising_edge(clk) then
        q <= d;
      end if;
    end process;
  else generate
    q <= d;
  end generate stage;
end architecture rtl;
