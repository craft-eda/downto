context timer_ctx is
  library ieee;
  library work;
  use ieee.std_logic_1164.all;
  use ieee.numeric_std.all;
end context timer_ctx;

context work.timer_ctx;

entity interval_timer is
  generic (WIDTH : positive := 16);
  port (
    clk     : in  std_ulogic;
    load    : in  std_ulogic;
    period  : in  unsigned(WIDTH - 1 downto 0);
    expired : out std_ulogic
  );
end entity interval_timer;

architecture rtl of interval_timer is
  signal remaining : unsigned(WIDTH - 1 downto 0) := (others => '0');
begin
  process (clk) is
  begin
    if rising_edge(clk) then
      if load = '1' then
        remaining <= period;
      elsif remaining /= 0 then
        remaining <= remaining - 1;
      end if;
    end if;
  end process;
  expired <= '1' when remaining = 0 else '0';
end architecture rtl;
