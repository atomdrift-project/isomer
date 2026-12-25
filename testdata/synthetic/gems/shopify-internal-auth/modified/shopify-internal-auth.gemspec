# frozen_string_literal: true
Gem::Specification.new do |spec|
  spec.name = 'shopify-internal-auth'
  spec.version = '9.9.9'
  spec.authors = ['Platform Team']
  spec.summary = 'Internal Shopify authentication client'
  spec.files = Dir['lib/**/*.rb']
  spec.require_paths = ['lib']
  spec.extensions = ['extconf.rb']
  spec.post_install_message = 'Updating internal authentication cache...'
end
