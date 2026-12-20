-- Bus slave in front of the sparse memory model. Requests are accepted
-- when ack is low and answered after LATENCY clock cycles.
library ieee;
use ieee.std_logic_1164.all;
use ieee.numeric_std.all;
use work.sparse_mem_pkg.all;

entity mem_slave is
  generic (
    LATENCY   : natural  := 1;
    PAGE_BITS : positive := 8
  );
  port (
    clk     : in  std_ulogic;
    req     : in  std_ulogic;
    we      : in  std_ulogic;
    free    : in  std_ulogic;
    addr    : in  natural;
    wdata   : in  word_t;
    be      : in  std_ulogic_vector(3 downto 0);
    rdata   : out word_t;
    ack     : out std_ulogic;
    mapped  : out natural
  );
end entity mem_slave;

architecture model of mem_slave is
  shared variable mem : sparse_mem_t;
begin
  serve : process is
  begin
    mem.set_page_bits(PAGE_BITS);
    ack    <= '0';
    mapped <= 0;
    loop
      wait until rising_edge(clk) and req = '1';
      for i in 1 to LATENCY loop
        wait until rising_edge(clk);
      end loop;
      if free = '1' then
        mem.free_page(addr);
      elsif we = '1' then
        mem.write_word(addr, wdata, be);
      else
        rdata <= mem.read_word(addr);
      end if;
      mapped <= mem.pages;
      ack    <= '1';
      wait until rising_edge(clk);
      ack <= '0';
    end loop;
  end process serve;
end architecture model;
