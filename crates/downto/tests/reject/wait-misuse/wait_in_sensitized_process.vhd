library ieee;
use ieee.std_logic_1164.all;

entity shift_out is
  generic (WIDTH : positive := 8);
  port (
    clk  : in  std_ulogic;
    load : in  std_ulogic;
    data : in  std_ulogic_vector(WIDTH - 1 downto 0);
    sdo  : out std_ulogic
  );
end entity shift_out;

architecture rtl of shift_out is
  signal shreg : std_ulogic_vector(WIDTH - 1 downto 0) := (others => '0');
begin
  shift : process (clk) is
  begin
    if rising_edge(clk) then
      if load = '1' then
        shreg <= data;
        wait until load = '0';
      else
        shreg <= shreg(WIDTH - 2 downto 0) & '0';
      end if;
    end if;
  end process shift;
  sdo <= shreg(WIDTH - 1);
end architecture rtl;
