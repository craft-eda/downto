library ieee;
use ieee.std_logic_1164.all;

entity lane_flags is
  generic (LANES : positive := 4);
  port (
    clk   : in  std_ulogic;
    error : in  std_ulogic_vector(LANES - 1 downto 0);
    stuck : out std_ulogic_vector(LANES - 1 downto 0)
  );
end entity lane_flags;

architecture rtl of lane_flags is
begin
  lane : for i in 0 to LANES - 1 generate
    signal sticky : std_ulogic := '0';

    procedure latch(signal s : inout std_ulogic) is
    begin
      sticky <= '1';
    end procedure;
  begin
    hold : process (clk) is
    begin
      if rising_edge(clk) and error(i) = '1' then
        latch(sticky);
      end if;
    end process hold;
    stuck(i) <= sticky;
  end generate lane;
end architecture rtl;
