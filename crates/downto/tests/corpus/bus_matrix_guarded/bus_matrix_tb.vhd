context work.bus_ctx;
use work.bus_types.all;

entity bus_monitor is
  port (
    clk      : in std_ulogic;
    selected : in std_ulogic_vector;
    errors   : out natural
  );
end entity bus_monitor;

architecture rtl of bus_monitor is
begin
  process (clk) is
    variable n : natural := 0;
    variable hits : natural;
  begin
    if rising_edge(clk) then
      hits := 0;
      for i in selected'range loop
        if selected(i) = '1' then
          hits := hits + 1;
        end if;
      end loop;
      if hits > 1 then
        n := n + 1;
      end if;
      errors <= n;
    end if;
  end process;
end architecture rtl;

context work.bus_ctx;
use work.bus_types.all;

entity bus_matrix_tb is
end entity bus_matrix_tb;

architecture sim of bus_matrix_tb is
  constant KINDS : kind_list_t := (RAM, ROM, \I/O\, RAM);

  component bus_monitor is
    port (
      clk      : in std_ulogic;
      selected : in std_ulogic_vector;
      errors   : out natural
    );
  end component;

  for mon : bus_monitor use entity work.bus_monitor(rtl);

  signal clk      : std_ulogic := '0';
  signal irq_en   : std_ulogic := '1';
  signal txn      : txn_t(addr(15 downto 0), data(31 downto 0)) :=
    (addr => x"0000", data => 32x"0", write => '0');
  signal rdata    : std_ulogic_vector(31 downto 0);
  signal selected : std_ulogic_vector(KINDS'range);
  signal irq      : std_ulogic;
  signal history  : lanes32_t(0 to 2);
  signal errors   : natural;
  signal running  : boolean := true;
begin
  clk <= not clk after 5 ns when running;

  dut : configuration work.matrix_fast_cfg
    port map (clk, irq_en, txn, rdata, selected, irq, history);

  mon : component bus_monitor port map (clk, selected, errors);

  process is
    procedure access_bus(addr : unsigned(15 downto 0); data : std_ulogic_vector(31 downto 0); write : std_ulogic) is
    begin
      txn <= (addr => addr, data => data, write => write);
      wait until rising_edge(clk);
    end procedure;
  begin
    access_bus(x"0004", x"CAFE_F00D", '1');
    access_bus(x"0004", 32x"0", '0');
    for i in 1 to 3 loop
      wait until rising_edge(clk);
    end loop;
    assert rdata = x"CAFE_F00D" report "RAM read-back" severity failure;
    access_bus(decode_base(KINDS, 2), 32x"1", '1');
    wait for 2 ns;
    assert irq = '1' report "I/O write did not raise the interrupt" severity failure;
    irq_en <= '0';
    access_bus(x"0000", 32x"0", '0');
    wait for 2 ns;
    assert irq = 'Z' report "disconnected interrupt still driven" severity failure;
    assert errors = 0 report "overlapping decode windows" severity failure;
    running <= false;
    -- The clock stops after its pending edge.
    wait for 10 ns;
    report "bus_matrix_guarded: PASS";
    std.env.finish;
  end process;
end architecture sim;
