package sched_table is
  type slot_owner is (CPU, DMA, VIDEO, AUDIO);
  type schedule_t is array (0 to 7) of slot_owner;
  constant ROUND : schedule_t := (CPU, VIDEO, DMA, VIDEO, CPU, VIDEO, AUDIO, VIDEO, CPU);
end package sched_table;

use work.sched_table.all;

entity tdm_arbiter is
  port (
    slot  : in  natural range 0 to 7;
    owner : out slot_owner
  );
end entity tdm_arbiter;

architecture rtl of tdm_arbiter is
begin
  owner <= ROUND(slot);
end architecture rtl;

use work.sched_table.all;

entity tdm_top is
end entity tdm_top;

architecture sim of tdm_top is
  signal owner : slot_owner;
begin
  u : entity work.tdm_arbiter port map (slot => 0, owner => owner);
end architecture sim;
