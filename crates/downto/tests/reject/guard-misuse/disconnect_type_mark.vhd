library ieee;
use ieee.std_logic_1164.all;

entity reply_mux is
  port (
    sel0, sel1 : in  std_ulogic;
    r0, r1     : in  std_ulogic_vector(3 downto 0);
    reply      : out std_ulogic_vector(3 downto 0)
  );
end entity reply_mux;

architecture rtl of reply_mux is
  signal reply_bus : std_logic_vector(3 downto 0) bus;
  disconnect reply_bus : std_ulogic after 1 ns;
begin
  p0 : block (sel0 = '1') is
  begin
    reply_bus <= guarded std_logic_vector(r0);
  end block p0;

  p1 : block (sel1 = '1') is
  begin
    reply_bus <= guarded std_logic_vector(r1);
  end block p1;

  reply <= std_ulogic_vector(reply_bus);
end architecture rtl;
