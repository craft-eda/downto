-- Writes scattered words through the bus slave, remembering each write in
-- a linked-list queue, then reads them back in order, frees pages and
-- checks that freed pages read as uninitialised. A local model instance
-- checks byte-level behaviour directly.
library ieee;
use ieee.std_logic_1164.all;
use ieee.numeric_std.all;
use work.sparse_mem_pkg.all;

entity sparse_mem_tb is
  generic (
    WRITES    : positive := 64;
    PAGE_BITS : positive := 8;
    LATENCY   : natural  := 1
  );
end entity sparse_mem_tb;

architecture sim of sparse_mem_tb is
  signal clk    : std_ulogic := '0';
  signal req    : std_ulogic := '0';
  signal we     : std_ulogic := '0';
  signal free   : std_ulogic := '0';
  signal addr   : natural := 0;
  signal wdata  : word_t := (others => '0');
  signal be     : std_ulogic_vector(3 downto 0) := "1111";
  signal rdata  : word_t;
  signal ack    : std_ulogic;
  signal mapped : natural;
  signal stop   : boolean := false;

  -- Pending-check queue.
  type txn_t is record
    addr : natural;
    data : word_t;
  end record txn_t;
  type txn_node;
  type txn_ptr is access txn_node;
  type txn_node is record
    txn  : txn_t;
    link : txn_ptr;
  end record txn_node;

  shared variable local : sparse_mem_t;
begin
  clk <= not clk after 5 ns when not stop else '0';

  slave : entity work.mem_slave
    generic map (LATENCY => LATENCY, PAGE_BITS => PAGE_BITS)
    port map (clk => clk, req => req, we => we, free => free, addr => addr, wdata => wdata,
              be => be, rdata => rdata, ack => ack, mapped => mapped);

  stimulus : process is
    variable head, tail, node : txn_ptr := null;
    variable queued  : natural := 0;
    variable a       : natural;
    variable d       : word_t;
    variable lfsr    : unsigned(23 downto 0) := x"5EED01";

    procedure push(variable h, t : inout txn_ptr; constant item : in txn_t) is
      variable fresh : txn_ptr := new txn_node'(txn => item, link => null);
    begin
      if t = null then
        h := fresh;
      else
        t.link := fresh;
      end if;
      t := fresh;
    end procedure push;

    procedure pop(variable h, t : inout txn_ptr; variable item : out txn_t) is
      variable old : txn_ptr := h;
    begin
      assert h /= null report "pop from empty queue" severity failure;
      item := h.txn;
      h := h.link;
      if h = null then
        t := null;
      end if;
      deallocate(old);
    end procedure pop;

    procedure bus_cycle(constant write   : in std_ulogic;
                        constant drop    : in std_ulogic;
                        constant address : in natural;
                        constant value   : in word_t := (others => '0')) is
    begin
      wait until falling_edge(clk);
      we    <= write;
      free  <= drop;
      addr  <= address;
      wdata <= value;
      req   <= '1';
      wait until rising_edge(clk);
      req <= '0';
      wait until rising_edge(clk) and ack = '1';
    end procedure bus_cycle;

    variable item  : txn_t;
    variable later : txn_ptr;
  begin
    -- Direct checks of the protected type.
    local.set_page_bits(4);
    assert local.read_byte(100) = "UUUUUUUU" severity failure;
    local.write_byte(100, x"A5");
    local.write_word(1000, x"11223344", "0101");
    assert local.read_byte(100) = x"A5" severity failure;
    assert local.read_word(1000) = x"UU22UU44" severity failure;
    assert local.pages = 2 and local.is_mapped(96) and not local.is_mapped(112)
      severity failure;
    local.free_page(100);
    assert local.pages = 1 and not local.is_mapped(100) severity failure;
    local.clear;
    assert local.pages = 0 and local.allocations = 2 severity failure;

    -- Scattered writes over a 16 MiB space.
    for i in 1 to WRITES loop
      lfsr := lfsr(22 downto 0) & (lfsr(23) xor lfsr(22) xor lfsr(21) xor lfsr(16));
      a := to_integer(lfsr(23 downto 2)) * 4;
      d := std_ulogic_vector(to_unsigned(i mod 256, 8)) & std_ulogic_vector(lfsr);
      bus_cycle(write => '1', drop => '0', address => a, value => d);
      push(head, tail, (addr => a, data => d));
      queued := queued + 1;
    end loop;
    assert mapped > 0 and mapped <= WRITES severity failure;
    report "mapped pages after writes: " & integer'image(mapped);

    -- Read back in order. A later write to the same address supersedes an
    -- earlier one, so compare against the newest data for each address.
    node := head;
    while node /= null loop
      item := node.txn;
      bus_cycle('0', '0', item.addr);
      d := item.data;
      later := node.link;
      while later /= null loop
        if later.txn.addr = item.addr then
          d := later.txn.data;
        end if;
        later := later.link;
      end loop;
      assert rdata = d
        report "read " & to_hstring(rdata) & " at " & integer'image(item.addr)
          & ", expected " & to_hstring(d)
        severity failure;
      node := node.link;
    end loop;

    -- Free every page touched and check it reads back as 'U'.
    while head /= null loop
      pop(head, tail, item);
      queued := queued - 1;
      bus_cycle('0', '1', item.addr);
      bus_cycle('0', '0', item.addr);
      assert rdata = (rdata'range => 'U') severity failure;
    end loop;
    assert queued = 0 and tail = null severity failure;
    assert mapped = 0 report "pages left mapped: " & integer'image(mapped) severity failure;
    report "sparse_mem_model: PASS";
    stop <= true;
    wait for 10 ns;
    std.env.finish;
  end process stimulus;
end architecture sim;
