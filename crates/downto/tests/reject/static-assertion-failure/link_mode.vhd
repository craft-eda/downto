library ieee;
use ieee.std_logic_1164.all;

package serdes_plan is
  type link_mode is (X1_GEN1, X1_GEN2, X2_GEN2, X4_GEN2, X4_GEN3);
  constant BOARD_MODE : link_mode := X4_GEN3;
  function lanes_for(mode : link_mode) return positive;
end package serdes_plan;

package body serdes_plan is
  function lanes_for(mode : link_mode) return positive is
  begin
    case mode is
      when X1_GEN1 | X1_GEN2 => return 1;
      when X2_GEN2           => return 2;
      when X4_GEN2           => return 4;
      when others =>
        report "link mode " & link_mode'image(mode) & " is not supported" severity failure;
        return 1;
    end case;
  end function;
end package body serdes_plan;

library ieee;
use ieee.std_logic_1164.all;
use work.serdes_plan.all;

entity lane_bonder is
  port (
    clk   : in  std_ulogic;
    lanes : in  std_ulogic_vector(3 downto 0);
    word  : out std_ulogic_vector(3 downto 0)
  );
end entity lane_bonder;

architecture rtl of lane_bonder is
  constant LANES_USED : positive := lanes_for(BOARD_MODE);
begin
  word <= lanes when rising_edge(clk) and LANES_USED > 0;
end architecture rtl;
