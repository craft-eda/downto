library ieee;
use ieee.std_logic_1164.all;

entity watchdog is
  port (
    clk     : in  std_ulogic;
    rst     : in  std_ulogic;
    kick    : in  std_ulogic;
    timeout : out std_ulogic
  );
end entity watchdog;

architecture lockstep of watchdog is
  constant LIMIT : natural := 50_000;
  signal count   : natural range 0 to LIMIT := 0;
  signal expired : std_ulogic := '0';
  signal twin_timeout : std_ulogic;
begin
  tick : process (clk) is
  begin
    if rising_edge(clk) then
      if rst = '1' or kick = '1' then
        count   <= 0;
        expired <= '0';
      elsif count = LIMIT then
        expired <= '1';
      else
        count <= count + 1;
      end if;
    end if;
  end process tick;

  twin : entity work.watchdog port map (clk => clk, rst => rst, kick => kick, timeout => twin_timeout);

  compare : process (clk) is
  begin
    if rising_edge(clk) then
      assert expired = twin_timeout
        report "lockstep mismatch" severity error;
    end if;
  end process compare;

  timeout <= expired;
end architecture lockstep;
