library ieee;
use ieee.std_logic_1164.all;

entity error_logger is
  generic (CHANNELS : positive := 4);
  port (
    clk    : in  std_ulogic;
    errors : in  std_ulogic_vector(CHANNELS - 1 downto 0);
    enable : in  std_ulogic_vector(CHANNELS - 1 downto 0);
    count  : out natural
  );
end entity error_logger;

architecture rtl of error_logger is
begin
  log : process (clk) is
    variable total : natural := 0;
  begin
    if rising_edge(clk) then
      chan_loop : for c in 0 to CHANNELS - 1 loop
        gate : if enable(c) = '1' then
          if errors(c) = '0' then
            next gate;
          end if;
          total := total + 1;
        end if gate;
      end loop chan_loop;
      count <= total;
    end if;
  end process log;
end architecture rtl;
