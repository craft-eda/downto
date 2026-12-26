package power_pkg is
  type power_t is (OFF, SLEEP, IDLE, ACTIVE, BOOST);
  subtype awake_t is power_t range IDLE to BOOST;
end package;

use work.power_pkg.all;

entity clock_div is
  port (
    mode : in  awake_t;
    div  : out natural
  );
end entity;

architecture rtl of clock_div is
begin
  with mode select
    div <= 4 when IDLE,
           2 when ACTIVE,
           1 when BOOST,
           8 when SLEEP;
end architecture;
