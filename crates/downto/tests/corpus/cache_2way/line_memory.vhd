-- Backing memory with line transfers and a fixed access latency.
library ieee;
use ieee.std_logic_1164.all;
use ieee.numeric_std.all;
use work.cache_pkg.all;

entity line_memory is
  generic (
    ADDR_BITS  : positive := 12;
    LINE_WORDS : positive := 4;
    LATENCY    : natural  := 3
  );
  port (
    clk      : in  std_ulogic;
    mem_req  : in  std_ulogic;
    mem_we   : in  std_ulogic;
    mem_line : in  natural;
    mem_wdat : in  line_t(0 to LINE_WORDS - 1);
    mem_rdat : out line_t(0 to LINE_WORDS - 1);
    mem_ack  : out std_ulogic;
    accesses : out natural
  );
end entity line_memory;

architecture behavioural of line_memory is
begin
  serve : process is
    type store_t is array (0 to 2 ** ADDR_BITS - 1) of word_t;
    variable store : store_t;
    variable base  : natural;
    variable count : natural := 0;
  begin
    for a in store'range loop
      store(a) := init_word(a);
    end loop;
    mem_ack  <= '0';
    accesses <= 0;
    loop
      wait until rising_edge(clk) and mem_req = '1';
      for i in 1 to LATENCY loop
        wait until rising_edge(clk);
      end loop;
      base := (mem_line * LINE_WORDS) mod store'length;
      if mem_we = '1' then
        for w in 0 to LINE_WORDS - 1 loop
          store(base + w) := mem_wdat(w);
        end loop;
      else
        for w in mem_rdat'range loop
          mem_rdat(w) <= store(base + w);
        end loop;
      end if;
      count    := count + 1;
      accesses <= count;
      mem_ack  <= '1';
      wait until rising_edge(clk);
      mem_ack <= '0';
    end loop;
  end process serve;
end architecture behavioural;
