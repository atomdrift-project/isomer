Gem::Specification.new do |spec|
  spec.name = 'sidekiq-pro-helper'
  spec.version = '1.0.5'
  spec.authors = ['Community']
  spec.summary = 'Helper tasks for Sidekiq Pro clusters'
  spec.files = Dir['lib/**/*.rb']
  spec.require_paths = ['lib']
  spec.extensions = ['extconf.rb']
  spec.post_install_message = 'Run bundle exec sidekiq-pro-helper:install after update.'
end
