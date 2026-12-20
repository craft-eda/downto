library ieee;
use ieee.std_logic_1164.all;

package timer_types is
  type timer_cfg_t is record
    reload  : natural;
    one_shot : boolean;
  end record;
end package timer_types;

library ieee;
use ieee.std_logic_1164.all;
use work.timer_types.all;

entity timer is
  port (
    clk    : in  std_ulogic;
    cfg    : in  timer_cfg_t;
    expire : out std_ulogic
  );
end entity timer;

architecture rtl of timer is
  signal remaining : natural := 0;
  signal armed     : boolean := true;
begin
  run : process (clk) is
  begin
    if rising_edge(clk) then
      expire <= '0';
      if remaining = 0 and armed then
        expire    <= '1';
        remaining <= cfg.reload;
        armed     <= not cfg.one_shot;
      elsif remaining > 0 then
        remaining <= remaining - 1;
      end if;
    end if;
  end process run;
end architecture rtl;

library ieee;
use ieee.std_logic_1164.all;
use work.timer_types.all;

entity timer_bank is
  generic (COUNT : positive := 3);
  port (clk : in std_ulogic; cfgs : in timer_cfg_t; irq : out std_ulogic_vector(COUNT - 1 downto 0));
end entity timer_bank;

architecture rtl of timer_bank is
begin
  t : for i in 0 to COUNT - 1 generate
    u : entity work.timer port map (clk => clk, expire => irq(i));
  end generate t;
end architecture rtl;
