context work.bus_ctx;
use work.bus_types.all;

entity bus_matrix is
  generic (
    KINDS    : kind_list_t := (RAM, ROM, \I/O\, RAM);
    PIPELINE : natural := 2
  );
  port (
    clk      : in  std_ulogic;
    irq_en   : in  std_ulogic;
    txn      : in  txn_t(addr(15 downto 0), data(31 downto 0));
    rdata    : out std_ulogic_vector(31 downto 0);
    selected : out std_ulogic_vector(KINDS'range);
    irq      : out std_ulogic;
    history  : out lanes32_t(0 to PIPELINE)
  );
end entity bus_matrix;

architecture rtl of bus_matrix is
  component bus_target is
    generic (
      BASE  : unsigned(15 downto 0);
      WORDS : positive;
      KIND  : target_kind_t
    );
    port (
      clk   : in  std_ulogic;
      txn   : in  txn_t(addr(15 downto 0), data(31 downto 0));
      sel   : out std_ulogic;
      rdata : out std_logic_vector(31 downto 0);
      irq   : out std_ulogic
    );
  end component bus_target;

  signal data_bus : std_logic_vector(31 downto 0);
  signal sels     : wired_or_vector(KINDS'range);
  signal irq_line : wired_or_bit bus;
  signal strobe   : wired_or_bit register := '0';
  signal irqs     : std_ulogic_vector(KINDS'range);
  signal stages   : lanes32_t(0 to PIPELINE) := (others => (others => '0'));

  function window_words(k : target_kind_t) return positive is
  begin
    case k is
      when RAM    => return 64;
      when ROM    => return 32;
      when \I/O\  => return 4;
    end case;
  end function;

  constant IO_WINDOWS : natural := count_kind(KINDS, \I/O\);

  disconnect irq_line : wired_or_bit after 1 ns;
begin
  targets : for i in KINDS'range generate
    constant BASE : unsigned(15 downto 0) := decode_base(KINDS, i);
  begin
    u_target : component bus_target
      generic map (BASE => BASE, WORDS => window_words(KINDS(i)), KIND => KINDS(i))
      port map (clk, txn, sels(i), data_bus, irqs(i));

    irq_path : case KINDS(i) generate
      when io_alt : \I/O\ =>
        irq_gate : block (irq_en = '1') is
        begin
          irq_line <= guarded irqs(i);
        end block irq_gate;
      when mem_alt : RAM | ROM =>
        assert irqs(i) /= '1' report "memory target raised an interrupt" severity error;
    end generate irq_path;
  end generate targets;

  sample : block (clk = '1' and not clk'stable) is
  begin
    strobe <= guarded '1' when txn.write = '1' else '0';
  end block sample;

  stages(0) <= to_x01(data_bus);

  buffered : if deep : PIPELINE > 1 generate
    pipe : for s in 1 to PIPELINE generate
      stages(s) <= stages(s - 1) when rising_edge(clk);
    end generate pipe;
    rdata <= stages(PIPELINE);
  elsif single : PIPELINE = 1 generate
    stages(1) <= stages(0) when rising_edge(clk);
    rdata <= stages(1);
  else bare : generate
    rdata <= stages(0);
  end generate buffered;

  selected <= std_ulogic_vector(sels);
  irq      <= irq_line;
  history  <= stages;

  assert IO_WINDOWS <= 2
    report "at most two I/O windows are decoded" severity failure;
end architecture rtl;

configuration matrix_fast_cfg of bus_matrix is
  for rtl
    for targets
      for u_target : bus_target
        use entity work.bus_target(fast);
      end for;
    end for;
    for buffered(deep)
      for pipe
      end for;
    end for;
  end for;
end configuration matrix_fast_cfg;

configuration matrix_slow_cfg of bus_matrix is
  for rtl
    for targets(0 to 1)
      for all : bus_target
        use entity work.bus_target(slow);
      end for;
    end for;
    for targets(2 to 3)
      for u_target : bus_target
        use entity work.bus_target(fast);
      end for;
    end for;
  end for;
end configuration matrix_slow_cfg;
