package queue_gpkg is
  generic (
    type element_t;
    DEPTH : positive
  );
  type storage_t is array (0 to DEPTH - 1) of element_t;
  constant LAST_SLOT : natural := DEPTH - 1;
end package queue_gpkg;

package int_queue is new work.queue_gpkg generic map (element_t => integer);

use work.int_queue.all;

entity queue_mem is
  port (
    clk  : in  bit;
    we   : in  bit;
    slot : in  natural range 0 to LAST_SLOT;
    din  : in  integer;
    dout : out integer
  );
end entity queue_mem;

architecture rtl of queue_mem is
  signal mem : storage_t := (others => 0);
begin
  write : process (clk) is
  begin
    if clk'event and clk = '1' and we = '1' then
      mem(slot) <= din;
    end if;
  end process write;
  dout <= mem(slot);
end architecture rtl;
