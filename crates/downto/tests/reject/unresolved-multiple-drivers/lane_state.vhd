library ieee;
use ieee.std_logic_1164.all;

entity lane_status is
  generic (LANES : positive := 4);
  port (
    clk    : in  std_ulogic;
    errors : in  std_ulogic_vector(LANES - 1 downto 0);
    status : out std_ulogic_vector(1 downto 0)
  );
end entity lane_status;

architecture rtl of lane_status is
  signal summary : std_ulogic_vector(1 downto 0) := "00";
begin
  lane : for i in 0 to LANES - 1 generate
    watch : process (clk) is
    begin
      if rising_edge(clk) and errors(i) = '1' then
        summary <= std_ulogic_vector'("01") when i = 0 else "10";
      end if;
    end process watch;
  end generate lane;
  status <= summary;
end architecture rtl;
