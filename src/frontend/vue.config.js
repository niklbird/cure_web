const { defineConfig } = require('@vue/cli-service')
module.exports = defineConfig({
  transpileDependencies: true,
  publicPath: './',
  lintOnSave: true,
  devServer: {
    // "pnpm serve": answer the Fetch tab's requests with the tls-fetch helper
    setupMiddlewares: (middlewares, devServer) => {
      const { handler } = require('../../tls-fetch/server.js')
      devServer.app.get('/api/tls-cert', handler)
      return middlewares
    }
  },
  pluginOptions: {
    vuetify: {
			// https://github.com/vuetifyjs/vuetify-loader/tree/next/packages/vuetify-loader
		}
  }
})
