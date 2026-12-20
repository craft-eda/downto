library ieee;
use ieee.std_logic_1164.all;

entity shared_line is
  port (
    req_a, req_b : in  std_ulogic;
    release_time : in  time;
    line_out     : out std_logic
  );
end entity shared_line;

architecture rtl of shared_line is
  signal line : std_logic bus;
  disconnect line : std_logic after release_time;
begin
  drive_a : block (req_a = '1') is
  begin
    line <= guarded '1';
  end block drive_a;

  drive_b : block (req_b = '1') is
  begin
    line <= guarded '0';
  end block drive_b;

  line_out <= line;
end architecture rtl;
