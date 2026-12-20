library ieee;
use ieee.std_logic_1164.all;

entity cmd_decoder is
  port (
    clk   : in  std_ulogic;
    op    : in  std_ulogic_vector(3 downto 0);
    flush : in  std_ulogic;
    rd_en : out std_ulogic;
    wr_en : out std_ulogic
  );
end entity cmd_decoder;

architecture rtl of cmd_decoder is
  type ctrl_t is record
    rd : std_ulogic;
    wr : std_ulogic;
  end record;
  signal ctrl : ctrl_t := (rd => '0', wr => '0');
begin
  decode : process (clk) is
  begin
    if rising_edge(clk) then
      ctrl.rd <= op(0);
      ctrl.wr <= op(1);
    end if;
  end process decode;

  flush_ctl : process (flush) is
  begin
    ctrl.wr <= not flush;
  end process flush_ctl;

  rd_en <= ctrl.rd;
  wr_en <= ctrl.wr;
end architecture rtl;
