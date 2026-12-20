context base_ctx is
  library ieee;
  use ieee.std_logic_1164.all;
end context base_ctx;

context dsp_ctx is
  library ieee;
  context work.base_ctx;
  use ieee.numeric_std.all;
end context dsp_ctx;

context work.dsp_ctx;

entity accumulator is
  generic (WIDTH : positive := 24);
  port (
    clk   : in  std_ulogic;
    clear : in  std_ulogic;
    x     : in  signed(15 downto 0);
    acc   : out signed(WIDTH - 1 downto 0)
  );
end entity accumulator;

architecture rtl of accumulator is
  signal total : signed(WIDTH - 1 downto 0) := (others => '0');
begin
  process (clk) is
  begin
    if rising_edge(clk) then
      if clear = '1' then
        total <= (others => '0');
      else
        total <= total + resize(x, WIDTH);
      end if;
    end if;
  end process;
  acc <= total;
end architecture rtl;
