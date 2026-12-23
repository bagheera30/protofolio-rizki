// Agent Linux dengan docker dan kubectl. Credentials yang harus ada di Jenkins:
//   dockerhub       (Username with password) username + access token Docker Hub
//   protofolio-env  (Secret file)            file .env
//   kubeconfig      (Secret file)            kubeconfig cluster
pipeline {
  agent any
  options {
    disableConcurrentBuilds()
    buildDiscarder(logRotator(numToKeepStr: '10'))   // simpan 10 riwayat build terakhir
  }
  environment {
    DH = credentials('dockerhub')
    ENV_FILE = credentials('protofolio-env')
    IMAGE = "${DH_USR}/protofolio-rizki"
  }
  stages {
    stage('Checkout') {
      steps {
        git branch: 'dev', url: 'https://github.com/bagheera30/protofolio-rizki.git'
      }
    }
    stage('Build') {
      steps {
        sh '''
          val() { grep "^$1=" "$ENV_FILE" | cut -d= -f2- | tr -d '\\r'; }
          docker build \
            --build-arg VITE_URL_PROFILE="$(val VITE_URL_PROFILE)" \
            --build-arg VITE_URL_DOWNLOAD_CV="$(val VITE_URL_DOWNLOAD_CV)" \
            -f rust/Dockerfile -t "$IMAGE:$BUILD_NUMBER" -t "$IMAGE:latest" .
        '''
      }
    }
    stage('Push') {
      steps {
        sh '''
          echo "$DH_PSW" | docker login -u "$DH_USR" --password-stdin
          docker push "$IMAGE:$BUILD_NUMBER"
          docker push "$IMAGE:latest"
        '''
      }
      post {
        always { sh 'docker logout' }
      }
    }
    stage('Deploy') {
      environment {
        KUBECONFIG = credentials('kubeconfig')
      }
      steps {
        sh '''
          kubectl create namespace protofolio-rizki --dry-run=client -o yaml | kubectl apply -f -
          grep '^EMAIL_' "$ENV_FILE" | tr -d '\\r' \
            | kubectl -n protofolio-rizki create secret generic protofolio-rizki \
                --from-env-file=/dev/stdin --dry-run=client -o yaml \
            | kubectl apply -f -
          sed "s|image: .*|image: $IMAGE:$BUILD_NUMBER|" protofolio.yaml | kubectl apply -f -
          kubectl -n protofolio-rizki rollout status deployment/protofolio-rizki --timeout=180s
        '''
      }
    }
  }
  post {
    always {
      // Bersihkan image di server Jenkins. Yang di Docker Hub tetap ada.
      sh '''
        docker rmi "$IMAGE:$BUILD_NUMBER" || true
        docker image prune -f || true
      '''
    }
  }
}
