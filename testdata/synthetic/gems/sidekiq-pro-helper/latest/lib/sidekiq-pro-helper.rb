module SidekiqProHelper
  VERSION = '1.0.4'
  def self.configure
    yield self if block_given?
  end
end
