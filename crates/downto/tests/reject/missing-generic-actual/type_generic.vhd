library ieee;
use ieee.std_logic_1164.all;

entity skid_buffer is
  generic (
    type item_t;
    RESET_ITEM : item_t
  );
  port (
    clk      : in  std_ulogic;
    in_valid : in  std_ulogic;
    in_item  : in  item_t;
    ready    : in  std_ulogic;
    out_item : out item_t
  );
end entity skid_buffer;

architecture rtl of skid_buffer is
  signal held : item_t := RESET_ITEM;
begin
  hold : process (clk) is
  begin
    if rising_edge(clk) then
      if in_valid = '1' and ready = '1' then
        held <= in_item;
      end if;
    end if;
  end process hold;
  out_item <= held;
end architecture rtl;

library ieee;
use ieee.std_logic_1164.all;

entity cmd_stage is
  port (clk, valid, ready : in std_ulogic; cmd : in integer; cmd_out : out integer);
end entity cmd_stage;

architecture rtl of cmd_stage is
begin
  skid : entity work.skid_buffer
    generic map (RESET_ITEM => 0)
    port map (clk => clk, in_valid => valid, in_item => cmd, ready => ready, out_item => cmd_out);
end architecture rtl;
