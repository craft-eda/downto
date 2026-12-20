library ieee;
use ieee.std_logic_1164.all;

entity shared_status is
  port (
    sel_a, sel_b : in  std_ulogic;
    a, b         : in  std_ulogic;
    status       : out std_ulogic
  );
end entity shared_status;

architecture rtl of shared_status is
  signal status_bus : std_logic;
  disconnect status_bus : std_logic after 2 ns;
begin
  drive_a : block (sel_a = '1') is
  begin
    status_bus <= guarded a;
  end block drive_a;

  drive_b : block (sel_b = '1') is
  begin
    status_bus <= guarded b;
  end block drive_b;

  status <= status_bus;
end architecture rtl;
